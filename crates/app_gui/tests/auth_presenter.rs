#![allow(clippy::panic, clippy::unwrap_used)]

use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;

use app_gui::authentication::adapters::auth_presenter::{AuthPresenter, AuthUseCases};
use app_gui::authentication::adapters::auth_state::AuthState;
use app_gui::errors::adapters::error_report::{ErrorKindDto, ErrorReportDto};
use lib_authentication::{
    AuthorizationError, AuthorizationResult, AuthorizeCredentialGateway, ClearCredentialGateway,
    ClearCredentialGatewayError, Credential, Email, LoadCredentialGateway,
    LoginAndRememberCredentialsUseCase, LogoutUseCase, Password, RestoreSessionUseCase,
    SaveCredentialGateway, SaveCredentialGatewayError,
};
use pretty_assertions::assert_eq;

const EMAIL: &str = "someone@example.com";
const PASSWORD: &str = "hunter2";
const REASON: &str = "what went wrong";

#[test]
fn nobody_is_signed_in_at_first() {
    let presenter = presenter_over(FakeSam::default());

    assert_eq!(presenter.states().current(), AuthState::SignedOut);
}

#[test]
fn a_restored_session_signs_the_user_in_once_sam_accepts_it() {
    let presenter = presenter_over(FakeSam {
        remembered: remembered_credential(),
        ..FakeSam::default()
    });
    let states = states_of(&presenter);

    presenter.restore_session();

    assert_eq!(
        states.try_iter().collect::<Vec<_>>(),
        [AuthState::SignedOut, AuthState::Loading, signed_in()]
    );
}

#[test]
fn without_a_session_to_restore_the_user_stays_signed_out_and_sees_no_error() {
    let nobody_remembered = FakeSam::default();
    let rejected = FakeSam {
        remembered: remembered_credential(),
        authorize: Box::new(|| Ok(AuthorizationResult::Unauthorized)),
        ..FakeSam::default()
    };
    let rejected_but_kept = FakeSam {
        remembered: remembered_credential(),
        authorize: Box::new(|| Ok(AuthorizationResult::Unauthorized)),
        fails_to_clear: true,
        ..FakeSam::default()
    };
    let unreachable = FakeSam {
        remembered: remembered_credential(),
        authorize: Box::new(|| Err(network_failure())),
        ..FakeSam::default()
    };

    for sam in [nobody_remembered, rejected, rejected_but_kept, unreachable] {
        let presenter = presenter_over(sam);

        presenter.restore_session();

        assert_eq!(presenter.states().current(), AuthState::SignedOut);
    }
}

#[test]
fn signing_in_is_loading_until_sam_answers() {
    let (answer, answers) = mpsc::channel();
    let answers = Mutex::new(answers);
    let presenter = presenter_over(FakeSam {
        authorize: Box::new(move || answers.lock().unwrap().recv().unwrap()),
        ..FakeSam::default()
    });
    let states = states_of(&presenter);

    thread::scope(|scope| {
        scope.spawn(|| presenter.log_in(EMAIL.to_owned(), PASSWORD.to_owned()));
        assert_eq!(states.recv(), Ok(AuthState::SignedOut));
        assert_eq!(states.recv(), Ok(AuthState::Loading));

        answer.send(Ok(AuthorizationResult::Authorized)).unwrap();
        assert_eq!(states.recv(), Ok(signed_in()));
    });
}

#[test]
fn signing_in_needs_both_an_email_and_a_password_before_asking_sam() {
    for (email, password) in [("", ""), (EMAIL, ""), ("", PASSWORD)] {
        let presenter = presenter_over(FakeSam {
            authorize: Box::new(|| panic!("nothing should be sent to SAM")),
            ..FakeSam::default()
        });
        let states = states_of(&presenter);

        presenter.log_in(email.to_owned(), password.to_owned());

        assert_eq!(
            states.try_iter().collect::<Vec<_>>(),
            [AuthState::SignedOut, AuthState::MissingFields]
        );
    }
}

#[test]
fn signing_in_shows_why_sam_refused() {
    let refusals: [(Result<_, _>, AuthState); 3] = [
        (
            Ok(AuthorizationResult::Unauthorized),
            AuthState::Unauthorized,
        ),
        (Err(network_failure()), failure(ErrorKindDto::Network)),
        (
            Err(AuthorizationError::UnexpectedResponse {
                details: REASON.to_owned(),
            }),
            failure(ErrorKindDto::UnexpectedResponse),
        ),
    ];

    for (answer, state) in refusals {
        let presenter = presenter_over(FakeSam {
            authorize: Box::new(move || answer.clone()),
            ..FakeSam::default()
        });

        presenter.log_in(EMAIL.to_owned(), PASSWORD.to_owned());

        assert_eq!(presenter.states().current(), state);
    }
}

#[test]
fn a_login_that_cannot_be_remembered_still_signs_in_and_says_why() {
    let presenter = presenter_over(FakeSam {
        fails_to_save: true,
        ..FakeSam::default()
    });

    presenter.log_in(EMAIL.to_owned(), PASSWORD.to_owned());

    assert_eq!(
        presenter.states().current(),
        AuthState::SignedIn {
            not_remembered: Some(storage_failure())
        }
    );
}

#[test]
fn signing_out_ends_the_session() {
    let presenter = signed_in_presenter_over(FakeSam::default());
    let states = states_of(&presenter);

    presenter.sign_out();

    assert_eq!(
        states.try_iter().collect::<Vec<_>>(),
        [signed_in(), AuthState::Loading, AuthState::SignedOut]
    );
}

#[test]
fn signing_out_says_why_when_the_credential_cannot_be_forgotten() {
    let presenter = signed_in_presenter_over(FakeSam {
        fails_to_clear: true,
        ..FakeSam::default()
    });

    presenter.sign_out();

    assert_eq!(
        presenter.states().current(),
        AuthState::Failure {
            report: ErrorReportDto {
                kind: ErrorKindDto::LocalStorage,
                details: format!("Unable to clear credentials: {REASON}"),
            }
        }
    );
}

#[test]
fn a_panic_while_signing_in_is_a_failure_naming_it() {
    let panics: [Box<dyn Fn() -> Result<_, _> + Send + Sync>; 2] = [
        Box::new(|| panic!("what went wrong")),
        Box::new(|| panic!("{REASON}")),
    ];

    for authorize in panics {
        let presenter = presenter_over(FakeSam {
            authorize,
            ..FakeSam::default()
        });

        presenter.log_in(EMAIL.to_owned(), PASSWORD.to_owned());

        assert_eq!(presenter.states().current(), failure(ErrorKindDto::Unknown));
    }
}

fn signed_in_presenter_over(sam: FakeSam) -> AuthPresenter {
    let presenter = presenter_over(sam);
    presenter.log_in(EMAIL.to_owned(), PASSWORD.to_owned());
    presenter
}

fn states_of(presenter: &AuthPresenter) -> Receiver<AuthState> {
    let (subscriber, states) = mpsc::channel();
    presenter
        .states()
        .subscribe(move |state| subscriber.send(state).is_ok());
    states
}

const fn signed_in() -> AuthState {
    AuthState::SignedIn {
        not_remembered: None,
    }
}

fn failure(kind: ErrorKindDto) -> AuthState {
    AuthState::Failure {
        report: ErrorReportDto {
            kind,
            details: REASON.to_owned(),
        },
    }
}

fn storage_failure() -> ErrorReportDto {
    ErrorReportDto {
        kind: ErrorKindDto::LocalStorage,
        details: format!("Unable to perform credential storage operation: {REASON}"),
    }
}

fn network_failure() -> AuthorizationError {
    AuthorizationError::Transient {
        details: REASON.to_owned(),
    }
}

fn remembered_credential() -> Mutex<Option<Credential>> {
    Mutex::new(Some(Credential::new(
        Email::new(EMAIL.to_owned()),
        Password::new(PASSWORD.to_owned()),
    )))
}

fn presenter_over(sam: FakeSam) -> AuthPresenter {
    let sam = Arc::new(sam);

    AuthPresenter::new(AuthUseCases {
        login_and_remember_credentials: LoginAndRememberCredentialsUseCase::new(
            sam.clone(),
            sam.clone(),
        ),
        restore_session: RestoreSessionUseCase::new(sam.clone(), sam.clone(), sam.clone()),
        logout: LogoutUseCase::new(sam),
    })
}

/// SAM and the credential store. By default SAM authorizes everyone and nobody is remembered.
struct FakeSam {
    authorize: Box<dyn Fn() -> Result<AuthorizationResult, AuthorizationError> + Send + Sync>,
    remembered: Mutex<Option<Credential>>,
    fails_to_save: bool,
    fails_to_clear: bool,
}

impl Default for FakeSam {
    fn default() -> Self {
        Self {
            authorize: Box::new(|| Ok(AuthorizationResult::Authorized)),
            remembered: Mutex::default(),
            fails_to_save: false,
            fails_to_clear: false,
        }
    }
}

impl FakeSam {
    fn remembered(&self) -> MutexGuard<'_, Option<Credential>> {
        self.remembered
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

impl AuthorizeCredentialGateway for FakeSam {
    fn authorize(&self, _: &Credential) -> Result<AuthorizationResult, AuthorizationError> {
        (self.authorize)()
    }
}

impl SaveCredentialGateway for FakeSam {
    fn save(&self, credential: &Credential) -> Result<(), SaveCredentialGatewayError> {
        if self.fails_to_save {
            return Err(SaveCredentialGatewayError::UnableToPerformOperation {
                details: REASON.to_owned(),
            });
        }
        *self.remembered() = Some(credential.clone());
        Ok(())
    }
}

impl LoadCredentialGateway for FakeSam {
    fn load(&self) -> Option<Credential> {
        self.remembered().clone()
    }
}

impl ClearCredentialGateway for FakeSam {
    fn clear(&self) -> Result<(), ClearCredentialGatewayError> {
        if self.fails_to_clear {
            return Err(ClearCredentialGatewayError::UnableToPerformOperation {
                details: REASON.to_owned(),
            });
        }
        *self.remembered() = None;
        Ok(())
    }
}

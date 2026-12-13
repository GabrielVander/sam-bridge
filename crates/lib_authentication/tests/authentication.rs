use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use lib_authentication::{
    AuthorizationError, AuthorizationResult, AuthorizeCredentialGateway, ClearCredentialGateway,
    ClearCredentialGatewayError, Credential, Email, LoadCredentialGateway,
    LoginAndRememberCredentialsUseCase, LoginError, LoginOutcome, LogoutError, LogoutUseCase,
    Password, RestoreSessionError, RestoreSessionOutcome, RestoreSessionUseCase,
    SaveCredentialGateway, SaveCredentialGatewayError,
};
use pretty_assertions::assert_eq;

const EMAIL: &str = "someone@example.com";
const PASSWORD: &str = "hunter2";

#[test]
fn an_authorized_login_remembers_the_credential() {
    let store = empty_store();

    let result = log_in(sam_authorizing(), store.clone());

    assert_eq!(result, Ok(LoginOutcome::LoggedIn));
    assert_eq!(store.load(), Some(credential()));
}

#[test]
fn a_rejected_login_is_never_remembered() {
    let store = empty_store();

    let result = log_in(sam_rejecting(), store.clone());

    assert_eq!(result, Err(LoginError::InvalidEmailOrPassword));
    assert_eq!(store.load(), None);
}

#[test]
fn a_login_that_cannot_be_remembered_succeeds_and_says_why() {
    let result = log_in(sam_authorizing(), Arc::new(BrokenStore));

    assert_eq!(
        result,
        Ok(LoginOutcome::LoggedInWithoutRemembering(save_failure()))
    );
}

#[test]
fn a_login_sam_cannot_answer_fails_with_the_reason() {
    let result = log_in(sam_failing_with(connection_refused()), empty_store());

    assert_eq!(
        result,
        Err(LoginError::UnableToPerformAuthorization(
            connection_refused()
        ))
    );
}

#[test]
fn without_a_remembered_credential_there_is_no_session_to_restore() {
    let result = restore_session(sam_authorizing(), empty_store());

    assert_eq!(result, Ok(RestoreSessionOutcome::NoStoredCredentials));
}

#[test]
fn a_remembered_credential_sam_still_authorizes_restores_the_session() {
    let result = restore_session(sam_authorizing(), store_remembering(credential()));

    assert_eq!(result, Ok(RestoreSessionOutcome::Restored));
}

#[test]
fn a_remembered_credential_sam_rejects_is_forgotten() {
    let store = store_remembering(credential());

    let result = restore_session(sam_rejecting(), store.clone());

    assert_eq!(result, Ok(RestoreSessionOutcome::CredentialsRejected));
    assert_eq!(store.load(), None);
}

#[test]
fn a_rejected_credential_that_cannot_be_forgotten_is_reported() {
    let result = restore_session(sam_rejecting(), Arc::new(BrokenStore));

    assert_eq!(
        result,
        Err(RestoreSessionError::UnableToClearRejectedCredentials(
            clear_failure()
        ))
    );
}

#[test]
fn a_session_sam_cannot_answer_for_stays_remembered() {
    let store = store_remembering(credential());

    let result = restore_session(sam_failing_with(connection_refused()), store.clone());

    assert_eq!(
        result,
        Err(RestoreSessionError::UnableToPerformOperation(
            connection_refused()
        ))
    );
    assert_eq!(store.load(), Some(credential()));
}

#[test]
fn logging_out_forgets_the_remembered_credential() {
    let store = store_remembering(credential());

    let result = LogoutUseCase::new(store.clone()).execute();

    assert_eq!(result, Ok(()));
    assert_eq!(store.load(), None);
}

#[test]
fn a_logout_that_cannot_forget_the_credential_says_why() {
    let result = LogoutUseCase::new(Arc::new(BrokenStore)).execute();

    assert_eq!(
        result,
        Err(LogoutError::UnableToClearCredentials {
            details: "permission denied".to_owned()
        })
    );
}

fn log_in(
    sam: Arc<FakeSam>,
    store: Arc<dyn SaveCredentialGateway>,
) -> Result<LoginOutcome, LoginError> {
    LoginAndRememberCredentialsUseCase::new(sam, store)
        .execute(EMAIL.to_owned(), PASSWORD.to_owned())
}

fn restore_session<Store>(
    sam: Arc<FakeSam>,
    store: Arc<Store>,
) -> Result<RestoreSessionOutcome, RestoreSessionError>
where
    Store: LoadCredentialGateway + ClearCredentialGateway + 'static,
{
    RestoreSessionUseCase::new(store.clone(), store, sam).execute()
}

fn sam_authorizing() -> Arc<FakeSam> {
    Arc::new(FakeSam(Ok(AuthorizationResult::Authorized)))
}

fn sam_rejecting() -> Arc<FakeSam> {
    Arc::new(FakeSam(Ok(AuthorizationResult::Unauthorized)))
}

fn sam_failing_with(error: AuthorizationError) -> Arc<FakeSam> {
    Arc::new(FakeSam(Err(error)))
}

struct FakeSam(Result<AuthorizationResult, AuthorizationError>);

impl AuthorizeCredentialGateway for FakeSam {
    fn authorize(&self, _: &Credential) -> Result<AuthorizationResult, AuthorizationError> {
        self.0.clone()
    }
}

fn connection_refused() -> AuthorizationError {
    AuthorizationError::Transient {
        details: "connection refused".to_owned(),
    }
}

fn empty_store() -> Arc<InMemoryStore> {
    Arc::default()
}

fn store_remembering(credential: Credential) -> Arc<InMemoryStore> {
    Arc::new(InMemoryStore(Mutex::new(Some(credential))))
}

#[derive(Default)]
struct InMemoryStore(Mutex<Option<Credential>>);

impl SaveCredentialGateway for InMemoryStore {
    fn save(&self, credential: &Credential) -> Result<(), SaveCredentialGatewayError> {
        *self.remembered() = Some(credential.clone());
        Ok(())
    }
}

impl LoadCredentialGateway for InMemoryStore {
    fn load(&self) -> Option<Credential> {
        self.remembered().clone()
    }
}

impl ClearCredentialGateway for InMemoryStore {
    fn clear(&self) -> Result<(), ClearCredentialGatewayError> {
        *self.remembered() = None;
        Ok(())
    }
}

impl InMemoryStore {
    fn remembered(&self) -> MutexGuard<'_, Option<Credential>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Remembers a credential it can neither replace nor forget.
struct BrokenStore;

impl SaveCredentialGateway for BrokenStore {
    fn save(&self, _: &Credential) -> Result<(), SaveCredentialGatewayError> {
        Err(save_failure())
    }
}

impl LoadCredentialGateway for BrokenStore {
    fn load(&self) -> Option<Credential> {
        Some(credential())
    }
}

impl ClearCredentialGateway for BrokenStore {
    fn clear(&self) -> Result<(), ClearCredentialGatewayError> {
        Err(clear_failure())
    }
}

fn credential() -> Credential {
    Credential::new(
        Email::new(EMAIL.to_owned()),
        Password::new(PASSWORD.to_owned()),
    )
}

fn save_failure() -> SaveCredentialGatewayError {
    SaveCredentialGatewayError::UnableToPerformOperation {
        details: "disk full".to_owned(),
    }
}

fn clear_failure() -> ClearCredentialGatewayError {
    ClearCredentialGatewayError::UnableToPerformOperation {
        details: "permission denied".to_owned(),
    }
}

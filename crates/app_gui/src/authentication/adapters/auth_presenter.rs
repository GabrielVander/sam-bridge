use lib_authentication::{
    LoginAndRememberCredentialsUseCase, LogoutUseCase, RestoreSessionUseCase,
};

use crate::authentication::adapters::auth_state::AuthState;
use crate::errors::adapters::panic_report::reporting_panics;
use crate::presentation::adapters::state_stream::StateStream;

pub struct AuthPresenter {
    use_cases: AuthUseCases,
    states: StateStream<AuthState>,
}

impl AuthPresenter {
    #[must_use]
    pub fn new(use_cases: AuthUseCases) -> Self {
        Self {
            use_cases,
            states: StateStream::starting_with(AuthState::SignedOut),
        }
    }

    pub const fn states(&self) -> &StateStream<AuthState> {
        &self.states
    }

    pub fn restore_session(&self) {
        self.states.emit(AuthState::Loading);

        let restored = reporting_panics(|| self.use_cases.restore_session.execute().into());
        self.states.emit(restored.unwrap_or(AuthState::SignedOut));
    }

    pub fn log_in(&self, email: String, password: String) {
        if email.is_empty() || password.is_empty() {
            self.states.emit(AuthState::MissingFields);
            return;
        }

        let login = &self.use_cases.login_and_remember_credentials;
        self.show_outcome_of(|| login.execute(email, password).into());
    }

    pub fn sign_out(&self) {
        self.show_outcome_of(|| self.use_cases.logout.execute().into());
    }

    fn show_outcome_of(&self, run: impl FnOnce() -> AuthState) {
        self.states.emit(AuthState::Loading);

        let outcome = reporting_panics(run);
        self.states
            .emit(outcome.unwrap_or_else(|report| AuthState::Failure { report }));
    }
}

pub struct AuthUseCases {
    pub login_and_remember_credentials: LoginAndRememberCredentialsUseCase,
    pub restore_session: RestoreSessionUseCase,
    pub logout: LogoutUseCase,
}

use std::sync::Arc;

use flutter_rust_bridge::frb;

use crate::authentication::adapters::auth_presenter::AuthPresenter;
use crate::authentication::adapters::auth_state::AuthState;
use crate::frb_generated::StreamSink;

pub struct AuthBridge {
    presenter: Arc<AuthPresenter>,
}

impl AuthBridge {
    #[frb(ignore)]
    #[must_use]
    pub const fn over(presenter: Arc<AuthPresenter>) -> Self {
        Self { presenter }
    }

    #[frb(sync)]
    #[must_use]
    pub fn state(&self) -> AuthState {
        self.presenter.states().current()
    }

    pub fn states(&self, sink: StreamSink<AuthState>) {
        self.presenter
            .states()
            .subscribe(move |state| sink.add(state).is_ok());
    }

    pub fn restore_session(&self) {
        self.presenter.restore_session();
    }

    pub fn log_in(&self, email: String, password: String) {
        self.presenter.log_in(email, password);
    }

    pub fn sign_out(&self) {
        self.presenter.sign_out();
    }
}

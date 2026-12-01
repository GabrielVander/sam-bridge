//! Not every item here is used by every test binary that includes this
//! module, since each `tests/*.rs` file is compiled separately.
#![allow(dead_code)]

use std::sync::{Mutex, MutexGuard, PoisonError};

use lib_authentication::credential::{
    AuthorizationError, AuthorizationResult, AuthorizeCredentialGateway,
};
use lib_authentication::credential::{Credential, Email, Password};
use lib_authentication::remembered_credentials::{
    ClearCredentialGateway, ClearCredentialGatewayError, LoadCredentialGateway,
    SaveCredentialGateway, SaveCredentialGatewayError,
};

pub const EMAIL: &str = "someone@example.com";
pub const PASSWORD: &str = "hunter2";
pub const SAVE_FAILURE: &str = "disk full";
pub const CLEAR_FAILURE: &str = "Unable to remove the credential file: Permission denied";

#[must_use]
pub fn credential() -> Credential {
    Credential::new(
        Email::new(EMAIL.to_owned()),
        Password::new(PASSWORD.to_owned()),
    )
}

#[derive(Default)]
pub struct InMemoryCredentialStore {
    saved: Mutex<Option<Credential>>,
}

impl InMemoryCredentialStore {
    #[must_use]
    pub const fn holding(credential: Credential) -> Self {
        Self {
            saved: Mutex::new(Some(credential)),
        }
    }

    fn saved(&self) -> MutexGuard<'_, Option<Credential>> {
        self.saved.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl SaveCredentialGateway for InMemoryCredentialStore {
    fn save(&self, credential: &Credential) -> Result<(), SaveCredentialGatewayError> {
        *self.saved() = Some(credential.clone());
        Ok(())
    }
}

impl LoadCredentialGateway for InMemoryCredentialStore {
    fn load(&self) -> Option<Credential> {
        self.saved().clone()
    }
}

impl ClearCredentialGateway for InMemoryCredentialStore {
    fn clear(&self) -> Result<(), ClearCredentialGatewayError> {
        *self.saved() = None;
        Ok(())
    }
}

pub struct FakeAuthorizer {
    result: Result<AuthorizationResult, AuthorizationError>,
}

impl FakeAuthorizer {
    #[must_use]
    pub const fn authorizing() -> Self {
        Self {
            result: Ok(AuthorizationResult::Authorized),
        }
    }

    #[must_use]
    pub const fn rejecting() -> Self {
        Self {
            result: Ok(AuthorizationResult::Unauthorized),
        }
    }

    #[must_use]
    pub const fn failing_with(error: AuthorizationError) -> Self {
        Self { result: Err(error) }
    }
}

impl AuthorizeCredentialGateway for FakeAuthorizer {
    fn authorize(&self, _: &Credential) -> Result<AuthorizationResult, AuthorizationError> {
        self.result.clone()
    }
}

pub struct FailingCredentialSaver;

impl SaveCredentialGateway for FailingCredentialSaver {
    fn save(&self, _: &Credential) -> Result<(), SaveCredentialGatewayError> {
        Err(SaveCredentialGatewayError::UnableToPerformOperation {
            details: SAVE_FAILURE.to_owned(),
        })
    }
}

pub struct FailingCredentialClearer;

impl ClearCredentialGateway for FailingCredentialClearer {
    fn clear(&self) -> Result<(), ClearCredentialGatewayError> {
        Err(ClearCredentialGatewayError::UnableToPerformOperation {
            details: CLEAR_FAILURE.to_owned(),
        })
    }
}

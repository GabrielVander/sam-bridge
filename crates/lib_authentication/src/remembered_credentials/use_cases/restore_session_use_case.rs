use std::sync::Arc;

use thiserror::Error;

use crate::credential::Credential;
use crate::credential::{AuthorizationError, AuthorizationResult, AuthorizeCredentialGateway};
use crate::remembered_credentials::{
    ClearCredentialGateway, ClearCredentialGatewayError, LoadCredentialGateway,
};

#[derive(Clone)]
pub struct RestoreSessionUseCase {
    credential_loader: Arc<dyn LoadCredentialGateway>,
    credential_clearer: Arc<dyn ClearCredentialGateway>,
    authorizer: Arc<dyn AuthorizeCredentialGateway>,
}

impl RestoreSessionUseCase {
    pub fn new(
        credential_loader: Arc<dyn LoadCredentialGateway>,
        credential_clearer: Arc<dyn ClearCredentialGateway>,
        authorizer: Arc<dyn AuthorizeCredentialGateway>,
    ) -> Self {
        Self {
            credential_loader,
            credential_clearer,
            authorizer,
        }
    }

    pub fn execute(&self) -> Result<RestoreSessionOutcome, RestoreSessionError> {
        let Some(credential): Option<Credential> = self.credential_loader.load() else {
            return Ok(RestoreSessionOutcome::NoStoredCredentials);
        };

        match self.authorizer.authorize(&credential) {
            Ok(AuthorizationResult::Authorized) => Ok(RestoreSessionOutcome::Restored),
            Ok(AuthorizationResult::Unauthorized) => {
                self.credential_clearer
                    .clear()
                    .map_err(RestoreSessionError::UnableToClearRejectedCredentials)?;
                Ok(RestoreSessionOutcome::CredentialsRejected)
            }
            Err(error) => Err(RestoreSessionError::UnableToPerformOperation(error)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestoreSessionOutcome {
    Restored,
    NoStoredCredentials,
    CredentialsRejected,
}

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum RestoreSessionError {
    #[error(transparent)]
    UnableToPerformOperation(AuthorizationError),
    #[error("Unable to clear rejected credentials")]
    UnableToClearRejectedCredentials(#[source] ClearCredentialGatewayError),
}

use std::sync::Arc;

use lib_authentication::credential::Credential;
use lib_authentication::credential::{
    AuthorizationError, AuthorizationResult, AuthorizeCredentialGateway, FailureKind,
};

use crate::portal::adapters::diagnostics::error_chain;
use crate::portal::adapters::sam_client::{
    LoginOutcome, SamClient, SamClientError, SamCredentials,
};

pub struct AuthorizationGatewaySamImpl {
    client: Arc<dyn SamClient>,
}

impl AuthorizationGatewaySamImpl {
    pub fn new(client: Arc<dyn SamClient>) -> Self {
        Self { client }
    }
}

impl AuthorizeCredentialGateway for AuthorizationGatewaySamImpl {
    fn authorize(
        &self,
        credential: &Credential,
    ) -> Result<AuthorizationResult, AuthorizationError> {
        match self.client.login(&credential.into()) {
            Ok(LoginOutcome::Authenticated) => Ok(AuthorizationResult::Authorized),
            Ok(LoginOutcome::Rejected) | Err(SamClientError::SessionExpired) => {
                Ok(AuthorizationResult::Unauthorized)
            }
            Err(error @ SamClientError::RequestError { .. }) => {
                Err(unable_to_authorize(FailureKind::Transient, &error))
            }
            Err(error @ SamClientError::UnexpectedResponse { .. }) => {
                Err(unable_to_authorize(FailureKind::Unexpected, &error))
            }
        }
    }
}

fn unable_to_authorize(kind: FailureKind, error: &SamClientError) -> AuthorizationError {
    AuthorizationError::UnableToPerformOperation {
        kind,
        details: error_chain(error),
    }
}

impl From<&Credential> for SamCredentials {
    fn from(credential: &Credential) -> Self {
        Self {
            login: credential.email().as_str().to_owned(),
            password: credential.password().as_str().to_owned(),
        }
    }
}

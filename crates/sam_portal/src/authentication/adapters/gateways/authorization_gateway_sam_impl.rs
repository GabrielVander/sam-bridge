use authentication::{
    application::gateways::{AuthorizationError, AuthorizationResult, AuthorizeCredentialGateway},
    domain::entities::Credential,
};
use std::sync::Arc;

use crate::portal::client::{SamClient, SamClientError, SamCredentials};
use crate::portal::diagnostics::{error_chain, failure_kind};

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
            Ok(()) => Ok(AuthorizationResult::Authorized),
            Err(SamClientError::InvalidCredentials | SamClientError::SessionExpired) => {
                Ok(AuthorizationResult::Unauthorized)
            }
            Err(error) => Err(AuthorizationError::UnableToPerformOperation {
                kind: failure_kind(&error),
                details: error_chain(&error),
            }),
        }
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

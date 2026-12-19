use thiserror::Error;

use crate::credential::Credential;

pub trait AuthorizeCredentialGateway: Send + Sync {
    fn authorize(&self, credential: &Credential)
    -> Result<AuthorizationResult, AuthorizationError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthorizationResult {
    Authorized,
    Unauthorized,
}

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum AuthorizationError {
    #[error("Unable to perform credential authorization: {details}")]
    Transient { details: String },
    #[error("Unable to perform credential authorization: {details}")]
    UnexpectedResponse { details: String },
}

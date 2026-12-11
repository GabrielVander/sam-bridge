mod credential;
mod login;
mod logout;
mod remembered_credentials;

pub use credential::{
    AuthorizationError, AuthorizationResult, AuthorizeCredentialGateway, Credential, Email,
    FailureKind, Password,
};
pub use login::{LoginAndRememberCredentialsUseCase, LoginError, LoginOutcome};
pub use logout::{LogoutError, LogoutUseCase};
pub use remembered_credentials::{
    ClearCredentialGateway, ClearCredentialGatewayError, FileCredentialStore,
    LoadCredentialGateway, RestoreSessionError, RestoreSessionOutcome, RestoreSessionUseCase,
    SaveCredentialGateway, SaveCredentialGatewayError,
};

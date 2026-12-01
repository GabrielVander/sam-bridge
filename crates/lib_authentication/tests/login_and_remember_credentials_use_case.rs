use std::sync::Arc;

use lib_authentication::credential::AuthorizationError;
use lib_authentication::login::{LoginAndRememberCredentialsUseCase, LoginError, LoginOutcome};
use lib_authentication::remembered_credentials::{
    LoadCredentialGateway, SaveCredentialGatewayError,
};
use lib_shared_kernel::failure_kind::FailureKind;
use pretty_assertions::assert_eq;

#[path = "support/helpers.rs"]
mod support;
use support::{
    EMAIL, FailingCredentialSaver, FakeAuthorizer, InMemoryCredentialStore, PASSWORD, SAVE_FAILURE,
    credential,
};

#[test]
fn an_authorized_login_remembers_the_credential() {
    let store: Arc<InMemoryCredentialStore> = Arc::default();

    let result: Result<LoginOutcome, LoginError> = LoginAndRememberCredentialsUseCase::new(
        Arc::new(FakeAuthorizer::authorizing()),
        store.clone(),
    )
    .execute(EMAIL.to_owned(), PASSWORD.to_owned());

    assert_eq!(result, Ok(LoginOutcome::LoggedIn));
    assert_eq!(store.load(), Some(credential()));
}

#[test]
fn a_rejected_login_is_never_remembered() {
    let store: Arc<InMemoryCredentialStore> = Arc::default();

    let result: Result<LoginOutcome, LoginError> = LoginAndRememberCredentialsUseCase::new(
        Arc::new(FakeAuthorizer::rejecting()),
        store.clone(),
    )
    .execute(EMAIL.to_owned(), PASSWORD.to_owned());

    assert_eq!(result, Err(LoginError::InvalidEmailOrPassword));
    assert_eq!(store.load(), None);
}

#[test]
fn a_login_whose_credential_cannot_be_saved_is_not_remembered_and_says_why() {
    let result: Result<LoginOutcome, LoginError> = LoginAndRememberCredentialsUseCase::new(
        Arc::new(FakeAuthorizer::authorizing()),
        Arc::new(FailingCredentialSaver),
    )
    .execute(EMAIL.to_owned(), PASSWORD.to_owned());

    assert_eq!(
        result,
        Ok(LoginOutcome::LoggedInWithoutRemembering(
            SaveCredentialGatewayError::UnableToPerformOperation {
                details: SAVE_FAILURE.to_owned(),
            }
        ))
    );
}

#[test]
fn a_failed_authorization_is_reported_with_its_kind_and_details() {
    let error: AuthorizationError = AuthorizationError::UnableToPerformOperation {
        kind: FailureKind::Transient,
        details: "connection refused".to_owned(),
    };

    let result: Result<LoginOutcome, LoginError> = LoginAndRememberCredentialsUseCase::new(
        Arc::new(FakeAuthorizer::failing_with(error.clone())),
        Arc::new(FailingCredentialSaver),
    )
    .execute(EMAIL.to_owned(), PASSWORD.to_owned());

    assert_eq!(result, Err(LoginError::UnableToPerformAuthorization(error)));
}

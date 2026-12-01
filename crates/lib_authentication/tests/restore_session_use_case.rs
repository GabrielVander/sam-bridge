use std::sync::Arc;

use lib_authentication::credential::AuthorizationError;
use lib_authentication::remembered_credentials::{
    ClearCredentialGatewayError, LoadCredentialGateway,
};
use lib_authentication::remembered_credentials::{
    RestoreSessionError, RestoreSessionOutcome, RestoreSessionUseCase,
};
use lib_shared_kernel::failure_kind::FailureKind;
use pretty_assertions::assert_eq;

#[path = "support/helpers.rs"]
mod support;
use support::{
    CLEAR_FAILURE, FailingCredentialClearer, FakeAuthorizer, InMemoryCredentialStore, credential,
};

#[test]
fn without_a_stored_credential_there_is_nothing_to_restore() {
    let store: Arc<InMemoryCredentialStore> = Arc::default();

    let result: Result<RestoreSessionOutcome, RestoreSessionError> = RestoreSessionUseCase::new(
        store.clone(),
        store,
        Arc::new(FakeAuthorizer::authorizing()),
    )
    .execute();

    assert_eq!(result, Ok(RestoreSessionOutcome::NoStoredCredentials));
}

#[test]
fn a_stored_credential_that_is_still_authorized_restores_the_session() {
    let store: Arc<InMemoryCredentialStore> = remembering_a_credential();

    let result: Result<RestoreSessionOutcome, RestoreSessionError> = RestoreSessionUseCase::new(
        store.clone(),
        store,
        Arc::new(FakeAuthorizer::authorizing()),
    )
    .execute();

    assert_eq!(result, Ok(RestoreSessionOutcome::Restored));
}

#[test]
fn a_rejected_stored_credential_is_forgotten() {
    let store: Arc<InMemoryCredentialStore> = remembering_a_credential();

    let result: Result<RestoreSessionOutcome, RestoreSessionError> = RestoreSessionUseCase::new(
        store.clone(),
        store.clone(),
        Arc::new(FakeAuthorizer::rejecting()),
    )
    .execute();

    assert_eq!(result, Ok(RestoreSessionOutcome::CredentialsRejected));
    assert_eq!(store.load(), None);
}

#[test]
fn a_rejected_credential_that_cannot_be_forgotten_is_reported() {
    let result: Result<RestoreSessionOutcome, RestoreSessionError> = RestoreSessionUseCase::new(
        remembering_a_credential(),
        Arc::new(FailingCredentialClearer),
        Arc::new(FakeAuthorizer::rejecting()),
    )
    .execute();

    assert_eq!(
        result,
        Err(RestoreSessionError::UnableToClearRejectedCredentials(
            ClearCredentialGatewayError::UnableToPerformOperation {
                details: CLEAR_FAILURE.to_owned(),
            }
        ))
    );
}

#[test]
fn a_failed_authorization_keeps_the_stored_credential() {
    let store: Arc<InMemoryCredentialStore> = remembering_a_credential();
    let error: AuthorizationError = AuthorizationError::UnableToPerformOperation {
        kind: FailureKind::Transient,
        details: "connection refused".to_owned(),
    };

    let result: Result<RestoreSessionOutcome, RestoreSessionError> = RestoreSessionUseCase::new(
        store.clone(),
        store.clone(),
        Arc::new(FakeAuthorizer::failing_with(error.clone())),
    )
    .execute();

    assert_eq!(
        result,
        Err(RestoreSessionError::UnableToPerformOperation(error))
    );
    assert_eq!(store.load(), Some(credential()));
}

fn remembering_a_credential() -> Arc<InMemoryCredentialStore> {
    Arc::new(InMemoryCredentialStore::holding(credential()))
}

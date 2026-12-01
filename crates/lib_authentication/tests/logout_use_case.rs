use std::sync::Arc;

use lib_authentication::logout::{LogoutError, LogoutUseCase};
use lib_authentication::remembered_credentials::LoadCredentialGateway;
use pretty_assertions::assert_eq;

#[path = "support/helpers.rs"]
mod support;
use support::{CLEAR_FAILURE, FailingCredentialClearer, InMemoryCredentialStore, credential};

#[test]
fn logging_out_forgets_the_stored_credential() {
    let store: Arc<InMemoryCredentialStore> =
        Arc::new(InMemoryCredentialStore::holding(credential()));

    let result: Result<(), LogoutError> = LogoutUseCase::new(store.clone()).execute();

    assert_eq!(result, Ok(()));
    assert_eq!(store.load(), None);
}

#[test]
fn a_store_that_cannot_forget_is_reported_with_its_details() {
    let result: Result<(), LogoutError> =
        LogoutUseCase::new(Arc::new(FailingCredentialClearer)).execute();

    assert_eq!(
        result,
        Err(LogoutError::UnableToClearCredentials {
            details: CLEAR_FAILURE.to_owned()
        })
    );
}

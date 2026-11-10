use authentication::application::gateways::LoadCredentialGateway;
use authentication::application::use_cases::{LogoutError, LogoutUseCase};
use pretty_assertions::assert_eq;
use std::sync::Arc;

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

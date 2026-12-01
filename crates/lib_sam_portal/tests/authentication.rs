use std::sync::Arc;

use lib_authentication::credential::{
    AuthorizationError, AuthorizationResult, AuthorizeCredentialGateway,
};
use lib_authentication::credential::{Credential, Email, Password};
use lib_shared_kernel::failure_kind::FailureKind;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[path = "support/helpers.rs"]
mod support;
use support::{UNREACHABLE_SITE, failure_of, portal_for};

const EMAIL: &str = "someone@example.com";
const PASSWORD: &str = "hunter2";

#[test]
fn a_redirect_after_login_authorizes_the_credential() {
    let result = authorization_answered_with(ResponseTemplate::new(303));

    assert_eq!(result, Some(Ok(AuthorizationResult::Authorized)));
}

#[test]
fn the_invalid_credentials_marker_rejects_the_credential() {
    let result = authorization_answered_with(
        ResponseTemplate::new(200)
            .set_body_string("<p>* Oops... O usuário ou senha incorretos!</p>"),
    );

    assert_eq!(result, Some(Ok(AuthorizationResult::Unauthorized)));
}

#[test]
fn an_unexpected_page_fails_the_authorization() {
    let (kind, details) =
        authorization_answered_with(ResponseTemplate::new(200).set_body_string("<html></html>"))
            .and_then(failure_of)
            .expect("authorization should have failed");

    assert_eq!(kind, FailureKind::Unexpected);
    assert!(
        details.contains("Unexpected authentication response"),
        "got: {details}"
    );
}

#[test]
fn a_server_error_fails_instead_of_rejecting_the_credential() {
    let (kind, _) = authorization_answered_with(ResponseTemplate::new(500))
        .and_then(failure_of)
        .expect("authorization should have failed");

    assert_eq!(kind, FailureKind::Unexpected);
}

#[test]
fn an_unreachable_site_fails_naming_the_operation_but_never_the_credential() {
    let gateway: Arc<dyn AuthorizeCredentialGateway> = portal_for(UNREACHABLE_SITE)
        .map(|portal| portal.authorization_gateway())
        .expect("client should be built");

    let (kind, details) =
        failure_of(gateway.authorize(&credential())).expect("authorization should have failed");

    assert_eq!(kind, FailureKind::Transient);
    assert!(details.contains("authentication"), "got: {details}");
    assert!(!details.contains(PASSWORD), "got: {details}");
    assert!(!details.contains(EMAIL), "got: {details}");
}

fn authorization_answered_with(
    response: ResponseTemplate,
) -> Option<Result<AuthorizationResult, AuthorizationError>> {
    smol::block_on(async {
        let mock_server: MockServer = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/autenticar"))
            .respond_with(response)
            .mount(&mock_server)
            .await;

        let gateway: Arc<dyn AuthorizeCredentialGateway> = portal_for(&mock_server.uri())
            .map(|portal| portal.authorization_gateway())
            .ok()?;

        Some(gateway.authorize(&credential()))
    })
}

fn credential() -> Credential {
    Credential::new(
        Email::new(EMAIL.to_owned()),
        Password::new(PASSWORD.to_owned()),
    )
}

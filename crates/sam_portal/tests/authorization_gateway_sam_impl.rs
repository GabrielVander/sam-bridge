use std::sync::Arc;

use authentication::application::gateways::{
    AuthorizationError, AuthorizationResult, AuthorizeCredentialGateway, FailureKind,
};
use authentication::domain::entities::{Credential, Email, Password};
use sam_portal::authentication::adapters::gateways::AuthorizationGatewaySamImpl;
use sam_portal::portal::client::SamClientImpl;
use sam_portal::portal::http::SamOperations;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[path = "support/helpers.rs"]
mod support;
use support::{UNREACHABLE_SITE, sam_operations_for};

#[test]
fn given_a_303_response_authorization_succeeds() {
    smol::block_on(async {
        let mock_server: MockServer = MockServer::start().await;

        Mock::given(method("POST"))
            .and(path("/autenticar"))
            .respond_with(ResponseTemplate::new(303))
            .mount(&mock_server)
            .await;

        let gateway: AuthorizationGatewaySamImpl =
            build_gateway(&mock_server).expect("client should be built");

        let result: AuthorizationResult = gateway.authorize(&credential()).expect("should succeed");

        assert_eq!(result, AuthorizationResult::Authorized);
    });
}

#[test]
fn given_the_invalid_credentials_marker_authorization_is_unauthorized() {
    smol::block_on(async {
        let mock_server: MockServer = MockServer::start().await;

        Mock::given(method("POST"))
            .and(path("/autenticar"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_string("<p>* Oops... O usuário ou senha incorretos!</p>"),
            )
            .mount(&mock_server)
            .await;

        let gateway: AuthorizationGatewaySamImpl =
            build_gateway(&mock_server).expect("client should be built");

        let result: AuthorizationResult = gateway.authorize(&credential()).expect("should succeed");

        assert_eq!(result, AuthorizationResult::Unauthorized);
    });
}

#[test]
fn given_an_unexpected_response_authorization_fails() {
    smol::block_on(async {
        let mock_server: MockServer = MockServer::start().await;

        Mock::given(method("POST"))
            .and(path("/autenticar"))
            .respond_with(ResponseTemplate::new(200).set_body_string("<html></html>"))
            .mount(&mock_server)
            .await;

        let gateway: AuthorizationGatewaySamImpl =
            build_gateway(&mock_server).expect("client should be built");

        let (kind, details) =
            failure_of(gateway.authorize(&credential())).expect("authorization should have failed");

        assert_eq!(kind, FailureKind::Unexpected);
        assert!(
            details.contains("Unexpected authentication response"),
            "got: {details}"
        );
    });
}

#[test]
fn given_a_server_error_authorization_fails_instead_of_rejecting_the_credential() {
    smol::block_on(async {
        let mock_server: MockServer = MockServer::start().await;

        Mock::given(method("POST"))
            .and(path("/autenticar"))
            .respond_with(ResponseTemplate::new(500))
            .mount(&mock_server)
            .await;

        let gateway: AuthorizationGatewaySamImpl =
            build_gateway(&mock_server).expect("client should be built");

        let (kind, _) =
            failure_of(gateway.authorize(&credential())).expect("authorization should have failed");

        assert_eq!(kind, FailureKind::Unexpected);
    });
}

#[test]
fn given_a_connection_failure_authorization_fails() {
    smol::block_on(async {
        let client: reqwest::blocking::Client = reqwest::blocking::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .expect("client should be built");

        let sam_operations: SamOperations = SamOperations::new(
            client,
            UNREACHABLE_SITE,
            "autenticar",
            "painel",
            "alunos/listagem",
            "licoes/index",
        );
        let sam_client: Arc<SamClientImpl> = Arc::new(SamClientImpl::new(sam_operations));
        let gateway: AuthorizationGatewaySamImpl = AuthorizationGatewaySamImpl::new(sam_client);

        let (kind, details) =
            failure_of(gateway.authorize(&credential())).expect("authorization should have failed");

        assert_eq!(kind, FailureKind::Transient);
        assert!(details.contains("authentication"), "got: {details}");
        assert!(
            !details.contains("hunter2"),
            "the password must never appear in diagnostics, got: {details}"
        );
        assert!(
            !details.contains("someone@example.com"),
            "the email must never appear in diagnostics, got: {details}"
        );
    });
}

fn build_gateway(mock_server: &MockServer) -> Result<AuthorizationGatewaySamImpl, reqwest::Error> {
    let sam_operations: SamOperations = sam_operations_for(&mock_server.uri())?;

    let sam_client: Arc<SamClientImpl> = Arc::new(SamClientImpl::new(sam_operations));

    Ok(AuthorizationGatewaySamImpl::new(sam_client))
}

fn credential() -> Credential {
    Credential::new(
        Email::new("someone@example.com".to_owned()),
        Password::new("hunter2".to_owned()),
    )
}

fn failure_of(
    result: Result<AuthorizationResult, AuthorizationError>,
) -> Option<(FailureKind, String)> {
    match result {
        Err(AuthorizationError::UnableToPerformOperation { kind, details }) => {
            Some((kind, details))
        }
        Ok(_) => None,
    }
}

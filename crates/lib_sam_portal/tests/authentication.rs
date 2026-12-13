#![allow(clippy::unwrap_used, clippy::panic)]

use std::sync::Arc;
use std::time::Duration;

use lib_authentication::{AuthorizationError, AuthorizationResult, Credential, Email, Password};
use lib_sam_portal::{CachePolicy, CacheTtl, SamEndpoints, SamPortal, SamSite, SystemClock};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const UNREACHABLE_SITE: &str = "http://127.0.0.1:1";
const EMAIL: &str = "someone@example.com";
const PASSWORD: &str = "hunter2";

#[test]
fn the_credential_is_sent_as_sams_login_form() {
    let sam = sam_answering(ResponseTemplate::new(303));

    let _ = authorize_at(&sam.uri());

    let requests = smol::block_on(sam.received_requests()).unwrap();
    let forms: Vec<_> = requests
        .iter()
        .map(|request| String::from_utf8_lossy(&request.body))
        .collect();
    assert_eq!(forms, ["login=someone%40example.com&password=hunter2"]);
}

#[test]
fn a_redirect_after_login_authorizes_the_credential() {
    let result = authorization_answered_with(ResponseTemplate::new(303));

    assert_eq!(result, Ok(AuthorizationResult::Authorized));
}

#[test]
fn the_invalid_credentials_marker_rejects_the_credential() {
    let result = authorization_answered_with(
        ResponseTemplate::new(200)
            .set_body_string("<p>* Oops... O usuário ou senha incorretos!</p>"),
    );

    assert_eq!(result, Ok(AuthorizationResult::Unauthorized));
}

#[test]
fn any_other_answer_is_unexpected_instead_of_a_rejection() {
    for answer in [
        ResponseTemplate::new(200).set_body_string("<html></html>"),
        ResponseTemplate::new(500),
    ] {
        let result = authorization_answered_with(answer);

        assert!(
            matches!(result, Err(AuthorizationError::UnexpectedResponse { .. })),
            "got: {result:?}"
        );
    }
}

#[test]
fn an_unreachable_site_fails_naming_the_operation_but_never_the_credential() {
    let result = authorize_at(UNREACHABLE_SITE);

    let Err(AuthorizationError::Transient { details }) = result else {
        panic!("a network failure should be transient, got: {result:?}");
    };
    assert!(details.contains("authentication"), "got: {details}");
    assert!(!details.contains(PASSWORD), "got: {details}");
    assert!(!details.contains(EMAIL), "got: {details}");
}

fn authorization_answered_with(
    answer: ResponseTemplate,
) -> Result<AuthorizationResult, AuthorizationError> {
    authorize_at(&sam_answering(answer).uri())
}

fn sam_answering(answer: ResponseTemplate) -> MockServer {
    smol::block_on(async {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/autenticar"))
            .respond_with(answer)
            .mount(&server)
            .await;

        server
    })
}

fn authorize_at(base_url: &str) -> Result<AuthorizationResult, AuthorizationError> {
    portal_at(base_url)
        .authorization_gateway()
        .authorize(&Credential::new(
            Email::new(EMAIL.to_owned()),
            Password::new(PASSWORD.to_owned()),
        ))
}

fn portal_at(base_url: &str) -> SamPortal {
    let site = SamSite {
        base_url: base_url.to_owned(),
        endpoints: SamEndpoints::portal(),
    };
    let http_client = reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap();
    let uncached = CachePolicy {
        ttl: CacheTtl {
            students: Duration::ZERO,
            lessons: Duration::ZERO,
        },
        clock: Arc::new(SystemClock),
    };

    SamPortal::new(&site, http_client, uncached)
}

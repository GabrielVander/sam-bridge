#![allow(clippy::unwrap_used)]

use std::time::Duration;

use app_gui::authentication::adapters::auth_state::AuthState;
use app_gui::errors::adapters::error_report::{ErrorKindDto, ErrorReportDto};
use app_gui::infrastructure::application::Application;
use app_gui::infrastructure::composition::{
    Config, REQUEST_TIMEOUT, build_application_with, http_client_builder,
};
use app_gui::roster::adapters::roster_state::{RosterListingDto, RosterState};
use lib_sam_portal::{SamEndpoints, SamSite};
use pretty_assertions::assert_eq;
use tempfile::TempDir;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const EMPTY_LISTING: &str = r#"{"draw":"1","recordsTotal":0,"recordsFiltered":0,"data":[]}"#;

#[test]
fn a_login_redirect_is_read_as_success_instead_of_being_followed() {
    let sam = sam_answering([Mock::given(method("POST"))
        .and(path("/autenticar"))
        .respond_with(ResponseTemplate::new(303).insert_header("Location", "/painel"))]);
    let (application, _data_directory) = application_talking_to(&sam, REQUEST_TIMEOUT);

    log_in(&application);

    assert_eq!(application.authentication().state(), signed_in());
}

#[test]
fn the_session_cookie_from_login_is_sent_on_later_requests() {
    let sam = sam_answering([
        Mock::given(method("POST"))
            .and(path("/autenticar"))
            .respond_with(
                ResponseTemplate::new(303).insert_header("Set-Cookie", "session=abc; Path=/"),
            ),
        Mock::given(method("GET"))
            .and(path("/painel"))
            .and(header("cookie", "session=abc"))
            .respond_with(ResponseTemplate::new(200)),
        Mock::given(method("GET"))
            .and(path("/alunos/listagem"))
            .and(header("cookie", "session=abc"))
            .respond_with(json_response(EMPTY_LISTING)),
    ]);
    let (application, _data_directory) = application_talking_to(&sam, REQUEST_TIMEOUT);
    log_in(&application);

    application.roster().load();

    let state = application.roster().state();
    let RosterState::Loaded { listing, .. } = state else {
        panic!("the students should be listed, got {state:?}");
    };
    assert_eq!(listing, RosterListingDto::NoStudents);
}

#[test]
fn repeated_reads_of_the_students_listing_hit_the_site_once() {
    let sam = sam_answering([
        Mock::given(method("GET"))
            .and(path("/painel"))
            .respond_with(ResponseTemplate::new(200)),
        Mock::given(method("GET"))
            .and(path("/alunos/listagem"))
            .respond_with(json_response(EMPTY_LISTING)),
    ]);
    let (application, _data_directory) = application_talking_to(&sam, REQUEST_TIMEOUT);

    application.roster().load();
    application.roster().load();

    let listing_requests = smol::block_on(sam.received_requests())
        .unwrap()
        .iter()
        .filter(|request| request.url.path() == "/alunos/listagem")
        .count();
    assert_eq!(listing_requests, 1);
}

#[test]
fn a_sam_slower_than_the_request_timeout_fails_as_a_network_error() {
    let sam = sam_answering([Mock::given(method("POST"))
        .and(path("/autenticar"))
        .respond_with(ResponseTemplate::new(303).set_delay(Duration::from_millis(1500)))]);
    let (application, _data_directory) = application_talking_to(&sam, Duration::from_millis(200));

    log_in(&application);

    let state = application.authentication().state();
    let AuthState::Failure { report } = state else {
        panic!("the login should have been abandoned, got {state:?}");
    };
    assert_eq!(report.kind, ErrorKindDto::Network);
    assert!(
        report.details.contains("timed out"),
        "got: {}",
        report.details
    );
}

#[test]
fn credentials_remembered_at_login_are_restored_from_the_same_data_directory() {
    let sam = sam_answering([Mock::given(method("POST"))
        .and(path("/autenticar"))
        .respond_with(ResponseTemplate::new(303))]);
    let data_dir = tempfile::tempdir().unwrap();
    let first_run = build_application_with(
        &config_for(&sam.uri()),
        data_dir.path(),
        http_client_builder(REQUEST_TIMEOUT),
    )
    .unwrap();
    log_in(&first_run);

    let second_run = build_application_with(
        &config_for(&sam.uri()),
        data_dir.path(),
        http_client_builder(REQUEST_TIMEOUT),
    )
    .unwrap();

    second_run.authentication().restore_session();
    assert_eq!(second_run.authentication().state(), signed_in());
}

#[test]
fn the_request_timeout_outlasts_the_slowest_sam_response_observed() {
    const SLOWEST_OBSERVED_RESPONSE: Duration = Duration::from_millis(87_500);

    assert!(REQUEST_TIMEOUT > SLOWEST_OBSERVED_RESPONSE);
}

#[test]
fn when_the_http_client_cannot_be_built_the_application_reports_why() {
    let credential_dir = tempfile::tempdir().unwrap();
    let impossible_tls_range = reqwest::blocking::Client::builder()
        .min_tls_version(reqwest::tls::Version::TLS_1_3)
        .max_tls_version(reqwest::tls::Version::TLS_1_2);

    let result = build_application_with(
        &config_for("http://127.0.0.1:1"),
        credential_dir.path(),
        impossible_tls_range,
    );

    let report = result.err().map(ErrorReportDto::from).unwrap();
    assert_eq!(report.kind, ErrorKindDto::Unknown);
    assert!(
        report
            .details
            .starts_with("Unable to build the HTTP client: "),
        "the details should include the underlying cause, got: {}",
        report.details
    );
}

fn sam_answering<const COUNT: usize>(mocks: [Mock; COUNT]) -> MockServer {
    smol::block_on(async {
        let server = MockServer::start().await;
        for mock in mocks {
            mock.mount(&server).await;
        }

        server
    })
}

fn application_talking_to(sam: &MockServer, timeout: Duration) -> (Application, TempDir) {
    let data_directory = tempfile::tempdir().unwrap();
    let application = build_application_with(
        &config_for(&sam.uri()),
        data_directory.path(),
        http_client_builder(timeout),
    )
    .unwrap();

    (application, data_directory)
}

fn log_in(application: &Application) {
    application
        .authentication()
        .log_in("user@example.com".to_owned(), "hunter2".to_owned());
}

const fn signed_in() -> AuthState {
    AuthState::SignedIn {
        not_remembered: None,
    }
}

fn config_for(base_url: &str) -> Config {
    Config {
        sam_site: SamSite {
            base_url: base_url.to_owned(),
            endpoints: SamEndpoints::portal(),
        },
    }
}

fn json_response(body: &str) -> ResponseTemplate {
    ResponseTemplate::new(200)
        .set_body_string(body)
        .insert_header("Content-Type", "application/json")
}

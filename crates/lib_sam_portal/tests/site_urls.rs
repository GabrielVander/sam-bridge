#![allow(clippy::unwrap_used)]

use std::sync::Arc;
use std::time::Duration;

use lib_authentication::{Credential, Email, Password};
use lib_sam_portal::{CachePolicy, CacheTtl, SamEndpoints, SamPortal, SamSite, SystemClock};
use lib_student::StudentId;
use wiremock::{Mock, MockServer, ResponseTemplate};

#[test]
fn one_slash_joins_the_base_url_and_an_endpoint_however_they_are_written() {
    for (base_url_ending, endpoint_beginning) in [("", ""), ("", "/"), ("/", ""), ("/", "/")] {
        let sam = sam_answering_every_request();
        let site = SamSite {
            base_url: format!("{}{base_url_ending}", sam.uri()),
            endpoints: SamEndpoints {
                authentication: format!("{endpoint_beginning}autenticar"),
                dashboard: format!("{endpoint_beginning}painel"),
                students_listing: format!("{endpoint_beginning}alunos/listagem"),
                student_lessons: format!("{endpoint_beginning}licoes/index"),
            },
        };

        perform_every_operation(&site);

        assert_eq!(
            paths_requested(&sam),
            [
                "/autenticar",
                "/painel",
                "/alunos/listagem",
                "/licoes/index/500132",
            ],
            "base URL ending in {base_url_ending:?}, endpoints beginning with {endpoint_beginning:?}"
        );
    }
}

fn sam_answering_every_request() -> MockServer {
    smol::block_on(async {
        let server = MockServer::start().await;
        Mock::given(wiremock::matchers::any())
            .respond_with(ResponseTemplate::new(200))
            .mount(&server)
            .await;

        server
    })
}

fn perform_every_operation(site: &SamSite) {
    let portal = portal_for(site);

    let _ = portal.authorization_gateway().authorize(&Credential::new(
        Email::new("someone@example.com".to_owned()),
        Password::new("hunter2".to_owned()),
    ));
    let _ = portal.student_gateway().get_available_records();
    let _ = portal
        .student_lessons_gateway()
        .get_all_for_student_with_id(&StudentId::new("500132".to_owned()));
}

fn portal_for(site: &SamSite) -> SamPortal {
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

    SamPortal::new(site, http_client, uncached)
}

fn paths_requested(sam: &MockServer) -> Vec<String> {
    smol::block_on(sam.received_requests())
        .unwrap()
        .iter()
        .map(|request| request.url.path().to_owned())
        .collect()
}

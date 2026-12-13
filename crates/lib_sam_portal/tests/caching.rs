#![allow(clippy::unwrap_used)]

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use lib_authentication::{
    AuthorizationError, AuthorizationResult, AuthorizeCredentialGateway, Credential, Email,
    Password,
};
use lib_sam_portal::{CachePolicy, CacheTtl, Clock, SamEndpoints, SamPortal, SamSite};
use lib_student::{
    MusicianProfileGateway, StudentGateway, StudentGatewayError, StudentId, StudentLessonsGateway,
    StudentLessonsGatewayError,
};
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

const STUDENTS_TTL: Duration = Duration::from_secs(300);
const LESSONS_TTL: Duration = Duration::from_secs(60);

#[test]
fn the_student_and_musician_profile_gateways_share_a_single_listing_fetch() {
    let sam = Sam::start();
    sam.site.lists(&["1"]);

    sam.listed_ids().unwrap();
    sam.profiles
        .get_by_id(&StudentId::new("1".to_owned()))
        .unwrap();
    sam.listed_ids().unwrap();

    assert_eq!(sam.requests_to("/alunos/listagem"), 1);
    assert_eq!(sam.requests_to("/painel"), 1);
}

#[test]
fn students_are_served_from_the_cache_within_their_ttl() {
    let sam = Sam::start();
    sam.site.lists(&["1"]);

    sam.listed_ids().unwrap();
    sam.site.lists(&["1", "2"]);
    sam.clock
        .advance(STUDENTS_TTL.saturating_sub(Duration::from_secs(1)));

    assert_eq!(sam.listed_ids(), Ok(ids(&["1"])));
}

#[test]
fn students_are_fetched_again_once_their_ttl_elapses() {
    let sam = Sam::start();
    sam.site.lists(&["1"]);

    sam.listed_ids().unwrap();
    sam.site.lists(&["1", "2"]);
    sam.clock.advance(STUDENTS_TTL);

    assert_eq!(sam.listed_ids(), Ok(ids(&["1", "2"])));
}

#[test]
fn a_failed_students_fetch_is_not_cached() {
    let sam = Sam::start();
    sam.site.lists(&["1"]);
    sam.site.goes_down();

    assert!(sam.listed_ids().is_err());
    sam.site.recovers();

    assert_eq!(sam.listed_ids(), Ok(ids(&["1"])));
}

#[test]
fn a_failed_refresh_reports_the_failure_instead_of_stale_students() {
    let sam = Sam::start();
    sam.site.lists(&["1"]);

    sam.listed_ids().unwrap();
    sam.site.goes_down();
    sam.clock.advance(STUDENTS_TTL);

    assert!(sam.listed_ids().is_err());
}

#[test]
fn lessons_are_cached_per_student() {
    let sam = Sam::start();
    sam.site.records_lesson("A", "a1");
    sam.site.records_lesson("B", "b1");

    sam.lesson_ids("A").unwrap();
    sam.lesson_ids("B").unwrap();
    sam.site.records_lesson("A", "a2");
    sam.site.records_lesson("B", "b2");

    assert_eq!(sam.lesson_ids("A"), Ok(ids(&["a1"])));
    assert_eq!(sam.lesson_ids("B"), Ok(ids(&["b1"])));
}

#[test]
fn lessons_are_fetched_again_once_their_ttl_elapses() {
    let sam = Sam::start();
    sam.site.records_lesson("A", "a1");

    sam.lesson_ids("A").unwrap();
    sam.site.records_lesson("A", "a2");
    sam.clock.advance(LESSONS_TTL);

    assert_eq!(sam.lesson_ids("A"), Ok(ids(&["a2"])));
}

#[test]
fn a_failed_lessons_fetch_is_not_cached() {
    let sam = Sam::start();
    sam.site.records_lesson("A", "a1");
    sam.site.goes_down();

    assert!(sam.lesson_ids("A").is_err());
    sam.site.recovers();

    assert_eq!(sam.lesson_ids("A"), Ok(ids(&["a1"])));
}

#[test]
fn students_and_lessons_expire_independently() {
    let sam = Sam::start();
    sam.site.lists(&["1"]);
    sam.site.records_lesson("A", "a1");

    sam.listed_ids().unwrap();
    sam.lesson_ids("A").unwrap();
    sam.site.lists(&["1", "2"]);
    sam.site.records_lesson("A", "a2");
    sam.clock.advance(LESSONS_TTL);

    assert_eq!(sam.lesson_ids("A"), Ok(ids(&["a2"])));
    assert_eq!(sam.listed_ids(), Ok(ids(&["1"])));
}

#[test]
fn every_authorization_asks_the_site() {
    let sam = Sam::start();

    assert_eq!(sam.log_in(), Ok(AuthorizationResult::Authorized));
    sam.site.rejects_logins();

    assert_eq!(sam.log_in(), Ok(AuthorizationResult::Unauthorized));
}

#[test]
fn an_authorization_failure_reaches_the_caller() {
    let sam = Sam::start();
    sam.site.goes_down();

    assert!(sam.log_in().is_err());
}

#[test]
fn logging_in_discards_everything_cached_for_the_previous_session() {
    let sam = Sam::start();
    sam.site.lists(&["1"]);
    sam.site.records_lesson("A", "a1");

    sam.listed_ids().unwrap();
    sam.lesson_ids("A").unwrap();
    sam.site.lists(&["2"]);
    sam.site.records_lesson("A", "a2");
    sam.log_in().unwrap();

    assert_eq!(sam.listed_ids(), Ok(ids(&["2"])));
    assert_eq!(sam.lesson_ids("A"), Ok(ids(&["a2"])));
}

#[test]
fn a_rejected_login_also_discards_the_cache() {
    let sam = Sam::start();
    sam.site.lists(&["1"]);

    sam.listed_ids().unwrap();
    sam.site.lists(&["2"]);
    sam.site.rejects_logins();
    sam.log_in().unwrap();

    assert_eq!(sam.listed_ids(), Ok(ids(&["2"])));
}

struct Sam {
    server: MockServer,
    site: FakeSite,
    clock: Arc<FakeClock>,
    students: Arc<dyn StudentGateway>,
    profiles: Arc<dyn MusicianProfileGateway>,
    lessons: Arc<dyn StudentLessonsGateway>,
    authorization: Arc<dyn AuthorizeCredentialGateway>,
}

impl Sam {
    fn start() -> Self {
        let site = FakeSite::default();
        let server = serving(&site);
        let clock = Arc::new(FakeClock::new());
        let portal = portal_at(&server.uri(), clock.clone());

        Self {
            server,
            site,
            clock,
            students: portal.student_gateway(),
            profiles: portal.musician_profile_gateway(),
            lessons: portal.student_lessons_gateway(),
            authorization: portal.authorization_gateway(),
        }
    }

    fn listed_ids(&self) -> Result<Vec<String>, StudentGatewayError> {
        Ok(self
            .students
            .get_available_records()?
            .into_iter()
            .map(|student| student.id.as_str().to_owned())
            .collect())
    }

    fn lesson_ids(&self, student_id: &str) -> Result<Vec<String>, StudentLessonsGatewayError> {
        Ok(self
            .lessons
            .get_all_for_student_with_id(&StudentId::new(student_id.to_owned()))?
            .msa
            .into_iter()
            .filter_map(|lesson| lesson.id)
            .collect())
    }

    fn log_in(&self) -> Result<AuthorizationResult, AuthorizationError> {
        self.authorization.authorize(&Credential::new(
            Email::new("someone@example.com".to_owned()),
            Password::new("secret".to_owned()),
        ))
    }

    fn requests_to(&self, request_path: &str) -> usize {
        smol::block_on(self.server.received_requests())
            .unwrap()
            .iter()
            .filter(|request| request.url.path() == request_path)
            .count()
    }
}

fn serving(site: &FakeSite) -> MockServer {
    smol::block_on(async {
        let server = MockServer::start().await;
        Mock::given(any())
            .respond_with(site.clone())
            .mount(&server)
            .await;

        server
    })
}

fn portal_at(base_url: &str, clock: Arc<FakeClock>) -> SamPortal {
    let site = SamSite {
        base_url: base_url.to_owned(),
        endpoints: SamEndpoints::portal(),
    };
    let http_client = reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap();
    let cache = CachePolicy {
        ttl: CacheTtl {
            students: STUDENTS_TTL,
            lessons: LESSONS_TTL,
        },
        clock,
    };

    SamPortal::new(&site, http_client, cache)
}

#[derive(Clone, Default)]
struct FakeSite {
    state: Arc<Mutex<SiteState>>,
}

impl FakeSite {
    fn lists(&self, student_ids: &[&str]) {
        self.state().listed = ids(student_ids);
    }

    fn records_lesson(&self, student_id: &str, lesson_id: &str) {
        self.state()
            .latest_lesson
            .insert(student_id.to_owned(), lesson_id.to_owned());
    }

    fn goes_down(&self) {
        self.state().down = true;
    }

    fn recovers(&self) {
        self.state().down = false;
    }

    fn rejects_logins(&self) {
        self.state().rejects_logins = true;
    }

    fn state(&self) -> MutexGuard<'_, SiteState> {
        locked(&self.state)
    }
}

impl Respond for FakeSite {
    fn respond(&self, request: &Request) -> ResponseTemplate {
        site_response(&self.state(), request.url.path())
    }
}

#[derive(Default)]
struct SiteState {
    listed: Vec<String>,
    latest_lesson: HashMap<String, String>,
    down: bool,
    rejects_logins: bool,
}

fn ids(values: &[&str]) -> Vec<String> {
    values.iter().map(|&value| value.to_owned()).collect()
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn site_response(state: &SiteState, request_path: &str) -> ResponseTemplate {
    if request_path == "/painel" {
        return ResponseTemplate::new(200);
    }
    if state.down {
        return ResponseTemplate::new(500);
    }
    if request_path == "/autenticar" {
        return login_response(state);
    }
    if request_path == "/alunos/listagem" {
        return listing_response(&state.listed);
    }

    request_path.strip_prefix("/licoes/index/").map_or_else(
        || ResponseTemplate::new(404),
        |id| lessons_response(state.latest_lesson.get(id)),
    )
}

fn login_response(state: &SiteState) -> ResponseTemplate {
    if state.rejects_logins {
        return ResponseTemplate::new(200)
            .set_body_string("<p>* Oops... O usuário ou senha incorretos!</p>");
    }

    ResponseTemplate::new(303)
}

fn listing_response(student_ids: &[String]) -> ResponseTemplate {
    let rows: Vec<String> = student_ids
        .iter()
        .map(|id| {
            format!(r#"["{id}","FULANO DE TAL","SOMEWHERE","MÚSICO","VIOLINO","RJM","1","0"]"#)
        })
        .collect();

    ResponseTemplate::new(200)
        .set_body_string(format!(
            r#"{{"draw":"1","recordsTotal":{count},"recordsFiltered":{count},"data":[{rows}]}}"#,
            count = rows.len(),
            rows = rows.join(","),
        ))
        .insert_header("Content-Type", "application/json")
}

fn lessons_response(lesson_id: Option<&String>) -> ResponseTemplate {
    let rows: String = lesson_id.map_or_else(String::new, |id| {
        format!(r#"<tr id="msa_{id}"><td>01/01/2024</td></tr>"#)
    });

    ResponseTemplate::new(200)
        .set_body_string(format!(
            r#"<html><body><div id="msa"><table><tbody>{rows}</tbody></table></div></body></html>"#
        ))
        .insert_header("Content-Type", "text/html")
}

struct FakeClock {
    origin: Instant,
    elapsed: Mutex<Duration>,
}

impl FakeClock {
    fn new() -> Self {
        Self {
            origin: Instant::now(),
            elapsed: Mutex::new(Duration::ZERO),
        }
    }

    fn advance(&self, by: Duration) {
        let mut elapsed: MutexGuard<'_, Duration> = locked(&self.elapsed);
        *elapsed = elapsed.saturating_add(by);
    }
}

impl Clock for FakeClock {
    fn now(&self) -> Instant {
        let elapsed: Duration = *locked(&self.elapsed);
        self.origin.checked_add(elapsed).unwrap_or(self.origin)
    }
}

//! Learning tests: they pin how the real SAM site behaves, so a change there is noticed.
//!
//! They are ignored by default because they need an account:
//! `SAM_USERNAME=… SAM_PASSWORD=… cargo test -p lib_sam_portal --test exploring_the_sam_site -- --ignored`
//! Set `SAM_BASE_URL` to explore another installation.

#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use std::env;

use chrono::NaiveDate;
use reqwest::StatusCode;
use reqwest::blocking::{Client, Response};
use reqwest::header::{COOKIE, LOCATION};
use scraper::{Html, Selector};

const PUBLIC_SITE: &str = "https://musical.congregacao.org.br";
const SESSION_COOKIE: &str = "PHPSESSID";
const DASHBOARD: &str = "painel";
const STUDENTS_LISTING: &str = "alunos/listagem";
const LESSONS_OF_NOBODY: &str = "licoes/index/someStudent";
const LESSONS_WITH_MSA: &str = "licoes/index/500132";
const LESSONS_WITH_METHOD: &str = "licoes/index/545039";

#[test]
#[ignore = "explores the real SAM site; needs SAM credentials"]
fn the_login_address_serves_an_html_page() {
    let response = Visitor::anonymous().open("autenticar");

    assert_eq!(response.status(), StatusCode::OK);
    assert!(response.text().unwrap().starts_with("<!DOCTYPE html>"));
}

#[test]
#[ignore = "explores the real SAM site; needs SAM credentials"]
fn invalid_credentials_are_answered_with_a_message_on_the_page() {
    let response = Visitor::anonymous().log_in("someuser", "somepassword");

    assert_eq!(response.status(), StatusCode::OK);
    assert!(
        response
            .text()
            .unwrap()
            .contains("<p>* Oops... O usuário ou senha incorretos!</p>")
    );
}

#[test]
#[ignore = "explores the real SAM site; needs SAM credentials"]
fn valid_credentials_are_answered_with_a_redirect_and_a_session_cookie() {
    let response = Visitor::anonymous().log_in(&username(), &password());

    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert!(
        response
            .cookies()
            .any(|cookie| cookie.name() == SESSION_COOKIE)
    );
}

#[test]
#[ignore = "explores the real SAM site; needs SAM credentials"]
fn every_page_sends_an_anonymous_visitor_elsewhere_on_the_site() {
    for page in [DASHBOARD, STUDENTS_LISTING, LESSONS_OF_NOBODY] {
        let response = Visitor::anonymous().open(page);

        assert_eq!(response.status(), StatusCode::TEMPORARY_REDIRECT, "{page}");
        let destination = response.headers().get(LOCATION).unwrap().to_str().unwrap();
        assert!(destination.starts_with(&base_url()), "{page}");
    }
}

#[test]
#[ignore = "explores the real SAM site; needs SAM credentials"]
fn the_dashboard_opens_after_logging_in() {
    let response = Visitor::logged_in().open(DASHBOARD);

    assert_eq!(response.status(), StatusCode::OK);
    assert!(
        response
            .text()
            .unwrap()
            .contains("<span>Painel de Controle</span>")
    );
}

#[test]
#[ignore = "explores the real SAM site; needs SAM credentials"]
fn the_students_listing_breaks_when_the_dashboard_was_not_visited_first() {
    let response = Visitor::logged_in().open(STUDENTS_LISTING);

    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
}

#[test]
#[ignore = "explores the real SAM site; needs SAM credentials"]
fn the_students_listing_opens_after_visiting_the_dashboard() {
    let visitor = Visitor::logged_in();
    visitor.open(DASHBOARD);

    let response = visitor.open(STUDENTS_LISTING);

    assert_eq!(response.status(), StatusCode::OK);
    let listing: serde_json::Value = response.json().unwrap();
    assert!(listing.get("recordsTotal").is_some());
    assert!(listing.get("data").unwrap().is_array());
}

#[test]
#[ignore = "explores the real SAM site; needs SAM credentials"]
fn the_lessons_of_an_unknown_student_are_an_empty_page() {
    let response = Visitor::logged_in().open(LESSONS_OF_NOBODY);

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.text().unwrap(), "");
}

#[test]
#[ignore = "explores the real SAM site; needs SAM credentials"]
fn the_lessons_of_a_known_student_open_without_visiting_the_dashboard() {
    let response = Visitor::logged_in().open(LESSONS_WITH_MSA);

    assert_eq!(response.status(), StatusCode::OK);
    assert!(response.text().unwrap().contains("Lições Aprovadas"));
}

#[test]
#[ignore = "explores the real SAM site; needs SAM credentials"]
fn an_msa_lesson_is_a_row_of_eight_cells_opening_with_its_date() {
    let page = Visitor::logged_in().open(LESSONS_WITH_MSA).text().unwrap();

    let rows = cells_of_rows_identified_by("msa_", &page);

    assert_ne!(rows, Vec::<Vec<String>>::new());
    for row in rows {
        let [
            date,
            _phases,
            _pages,
            _lessons,
            _clef,
            _notes,
            _instructor,
            _actions,
        ] = row.as_slice()
        else {
            panic!("an MSA row should have eight cells, got {}", row.len());
        };
        assert!(is_a_date(date), "got: {date}");
    }
}

#[test]
#[ignore = "explores the real SAM site; needs SAM credentials"]
fn a_method_lesson_is_a_row_of_eight_cells_with_its_date_after_the_method() {
    let page = Visitor::logged_in()
        .open(LESSONS_WITH_METHOD)
        .text()
        .unwrap();

    let rows = cells_of_rows_identified_by("mtd_", &page);

    assert_ne!(rows, Vec::<Vec<String>>::new());
    for row in rows {
        let [
            _page,
            _lesson,
            method,
            date,
            _instructor,
            _recorded_at,
            _notes,
            _actions,
        ] = row.as_slice()
        else {
            panic!("a method row should have eight cells, got {}", row.len());
        };
        assert_ne!(method, "");
        assert!(is_a_date(date), "got: {date}");
    }
}

struct Visitor {
    client: Client,
    session: String,
}

impl Visitor {
    fn anonymous() -> Self {
        let client = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .unwrap();

        Self {
            client,
            session: String::new(),
        }
    }

    fn logged_in() -> Self {
        let visitor = Self::anonymous();
        let session = visitor
            .log_in(&username(), &password())
            .cookies()
            .find(|cookie| cookie.name() == SESSION_COOKIE)
            .map(|cookie| format!("{SESSION_COOKIE}={}", cookie.value()))
            .expect("SAM should accept the credentials");

        Self { session, ..visitor }
    }

    fn log_in(&self, username: &str, password: &str) -> Response {
        self.client
            .post(format!("{}/autenticar", base_url()))
            .form(&[("login", username), ("password", password)])
            .send()
            .expect("SAM should answer")
    }

    fn open(&self, page: &str) -> Response {
        self.client
            .get(format!("{}/{page}", base_url()))
            .header(COOKIE, &self.session)
            .send()
            .expect("SAM should answer")
    }
}

fn username() -> String {
    env::var("SAM_USERNAME").expect("set SAM_USERNAME to explore the real SAM site")
}

fn password() -> String {
    env::var("SAM_PASSWORD").expect("set SAM_PASSWORD to explore the real SAM site")
}

fn base_url() -> String {
    env::var("SAM_BASE_URL").unwrap_or_else(|_| PUBLIC_SITE.to_owned())
}

fn cells_of_rows_identified_by(id_prefix: &str, page: &str) -> Vec<Vec<String>> {
    let rows = Selector::parse(&format!(r#"tr[id^="{id_prefix}"]"#)).unwrap();
    let cells = Selector::parse("td").unwrap();

    Html::parse_document(page)
        .select(&rows)
        .map(|row| {
            row.select(&cells)
                .map(|cell| cell.text().collect::<String>().trim().to_owned())
                .collect()
        })
        .collect()
}

fn is_a_date(text: &str) -> bool {
    NaiveDate::parse_from_str(text, "%d/%m/%Y").is_ok()
}

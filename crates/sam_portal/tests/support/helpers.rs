#![allow(dead_code)]

use sam_portal::portal::client::{
    LoginOutcome, SamClient, SamClientError, SamClientImpl, SamCredentials, SamStudent,
    StudentLessonsPage,
};
use std::sync::Arc;
use std::time::Duration;

use authentication::login::AuthorizationError;
use sam_portal::portal::http::SamOperations;
use sam_portal::{CachePolicy, CacheTtl, SamEndpoints, SamPortal, SamSite, SystemClock};
use shared_kernel::failure_kind::FailureKind;
use student::lessons::{MusicianProfileGatewayError, StudentLessonsGatewayError};
use student::roster::StudentGatewayError;

pub const UNREACHABLE_SITE: &str = "http://127.0.0.1:1";

pub fn portal_for(base_url: &str) -> Result<SamPortal, reqwest::Error> {
    portal_with(
        &SamSite {
            base_url: base_url.to_owned(),
            endpoints: SamEndpoints::portal(),
        },
        uncached(),
    )
}

pub fn portal_with(site: &SamSite, cache: CachePolicy) -> Result<SamPortal, reqwest::Error> {
    let http_client: reqwest::blocking::Client = reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .cookie_store(true)
        .build()?;

    Ok(SamPortal::new(site, http_client, cache))
}

#[must_use]
pub fn uncached() -> CachePolicy {
    CachePolicy {
        ttl: CacheTtl {
            students: Duration::ZERO,
            lessons: Duration::ZERO,
        },
        clock: Arc::new(SystemClock),
    }
}

pub fn gateway_for<Gateway>(
    base_url: &str,
    gateway: impl FnOnce(Arc<dyn SamClient>) -> Gateway,
) -> Result<Gateway, reqwest::Error> {
    Ok(gateway(Arc::new(sam_client_for(base_url)?)))
}

#[must_use]
pub fn failure_of<T, Error: OperationFailure>(
    result: Result<T, Error>,
) -> Option<(FailureKind, String)> {
    result.err()?.kind_and_details()
}

pub trait OperationFailure {
    fn kind_and_details(self) -> Option<(FailureKind, String)>;
}

impl OperationFailure for AuthorizationError {
    fn kind_and_details(self) -> Option<(FailureKind, String)> {
        let Self::UnableToPerformOperation { kind, details } = self;
        Some((kind, details))
    }
}

impl OperationFailure for StudentGatewayError {
    fn kind_and_details(self) -> Option<(FailureKind, String)> {
        let Self::UnableToPerformOperation { kind, details } = self;
        Some((kind, details))
    }
}

impl OperationFailure for StudentLessonsGatewayError {
    fn kind_and_details(self) -> Option<(FailureKind, String)> {
        let Self::UnableToPerformOperation { kind, details } = self;
        Some((kind, details))
    }
}

impl OperationFailure for MusicianProfileGatewayError {
    fn kind_and_details(self) -> Option<(FailureKind, String)> {
        match self {
            Self::UnableToPerformOperation { kind, details } => Some((kind, details)),
            Self::NotFound | Self::NotAMusician => None,
        }
    }
}

pub fn sam_client_for(base_url: &str) -> Result<SamClientImpl, reqwest::Error> {
    sam_operations_for(base_url).map(SamClientImpl::new)
}

pub fn sam_operations_for(base_url: &str) -> Result<SamOperations, reqwest::Error> {
    let http_client: reqwest::blocking::Client = reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .cookie_store(true)
        .build()?;

    Ok(SamOperations::new(
        http_client,
        base_url,
        &SamEndpoints::portal(),
    ))
}

#[derive(Default)]
pub struct FakeSamClient {
    students: Vec<SamStudent>,
    lessons_page: StudentLessonsPage,
}

impl FakeSamClient {
    #[must_use]
    pub fn listing(students: Vec<SamStudent>) -> Self {
        Self {
            students,
            ..Self::default()
        }
    }

    #[must_use]
    pub fn showing_lessons(lessons_page: StudentLessonsPage) -> Self {
        Self {
            lessons_page,
            ..Self::default()
        }
    }
}

impl SamClient for FakeSamClient {
    fn login(&self, _credentials: &SamCredentials) -> Result<LoginOutcome, SamClientError> {
        Ok(LoginOutcome::Authenticated)
    }

    fn students(&self) -> Result<Vec<SamStudent>, SamClientError> {
        Ok(self.students.clone())
    }

    fn student_lessons(&self, _student_id: &str) -> Result<StudentLessonsPage, SamClientError> {
        Ok(self.lessons_page.clone())
    }
}

#[must_use]
pub fn sam_student(role: &str, level: &str, instrument: &str, location: &str) -> SamStudent {
    SamStudent {
        id: "99999".to_owned(),
        name: "CARLOS ALBERTO DE NOBREGA".to_owned(),
        location: location.to_owned(),
        role: role.to_owned(),
        instrument: instrument.to_owned(),
        level: level.to_owned(),
    }
}

#[must_use]
pub fn listing_of(rows: &[String]) -> String {
    format!(
        r#"{{"draw":"1","recordsTotal":{count},"recordsFiltered":{count},"data":[{rows}]}}"#,
        count = rows.len(),
        rows = rows.join(",")
    )
}

#[must_use]
pub fn listing_row(role: &str, level: &str, instrument: &str, location: &str) -> String {
    serde_json::json!([
        "99999",
        "CARLOS ALBERTO DE NOBREGA",
        location,
        role,
        instrument,
        level,
        "99999",
        "0"
    ])
    .to_string()
}

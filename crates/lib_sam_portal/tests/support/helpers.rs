#![allow(dead_code)]

use std::sync::Arc;
use std::time::Duration;

use lib_authentication::AuthorizationError;
use lib_sam_portal::{CachePolicy, CacheTtl, SamEndpoints, SamPortal, SamSite, SystemClock};
use lib_student::{MusicianProfileGatewayError, StudentGatewayError, StudentLessonsGatewayError};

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

#[must_use]
pub fn failure_of<T, Error: OperationFailure>(
    result: Result<T, Error>,
) -> Option<(Error::Kind, String)> {
    result.err()?.kind_and_details()
}

pub trait OperationFailure {
    type Kind;

    fn kind_and_details(self) -> Option<(Self::Kind, String)>;
}

impl OperationFailure for AuthorizationError {
    type Kind = Failure;

    fn kind_and_details(self) -> Option<(Self::Kind, String)> {
        Some(match self {
            Self::Transient { details } => (Failure::Transient, details),
            Self::UnexpectedResponse { details } => (Failure::UnexpectedResponse, details),
        })
    }
}

impl OperationFailure for StudentGatewayError {
    type Kind = Failure;

    fn kind_and_details(self) -> Option<(Self::Kind, String)> {
        Some(match self {
            Self::Transient { details } => (Failure::Transient, details),
            Self::UnexpectedResponse { details } => (Failure::UnexpectedResponse, details),
            Self::SessionExpired { details } => (Failure::SessionExpired, details),
        })
    }
}

impl OperationFailure for StudentLessonsGatewayError {
    type Kind = Failure;

    fn kind_and_details(self) -> Option<(Self::Kind, String)> {
        Some(match self {
            Self::Transient { details } => (Failure::Transient, details),
            Self::UnexpectedResponse { details } => (Failure::UnexpectedResponse, details),
            Self::SessionExpired { details } => (Failure::SessionExpired, details),
        })
    }
}

impl OperationFailure for MusicianProfileGatewayError {
    type Kind = Failure;

    fn kind_and_details(self) -> Option<(Self::Kind, String)> {
        match self {
            Self::Transient { details } => Some((Failure::Transient, details)),
            Self::UnexpectedResponse { details } => Some((Failure::UnexpectedResponse, details)),
            Self::SessionExpired { details } => Some((Failure::SessionExpired, details)),
            Self::NotFound | Self::NotAMusician => None,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Failure {
    Transient,
    UnexpectedResponse,
    SessionExpired,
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

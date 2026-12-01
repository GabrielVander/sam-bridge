mod authentication_parser;
mod dashboard_parser;
mod dom;
mod method_lessons;
mod msa_lessons;
mod students_listing;

pub use authentication_parser::*;
pub use dashboard_parser::*;
pub use method_lessons::*;
pub use msa_lessons::*;
use reqwest::StatusCode;
pub use students_listing::*;
use thiserror::Error;

use crate::portal::adapters::sam_pages::StudentLessonsPage;

pub fn parse_student_lessons_page(
    response_status: StatusCode,
    body: &str,
) -> Result<StudentLessonsPage, PageError> {
    if response_status != StatusCode::OK {
        return Err(PageError::UnexpectedStatus {
            page: "student lessons",
            status: response_status,
        });
    }

    Ok(StudentLessonsPage {
        msa: parse_msa_lessons_body(body),
        method: parse_method_lessons_body(body),
    })
}

#[derive(Error, Debug)]
pub enum PageError {
    #[error("Unexpected status for {page} response: {status:?}")]
    UnexpectedStatus {
        page: &'static str,
        status: StatusCode,
    },
    #[error("Unable to decode student listing JSON response")]
    MalformedStudentListing(#[source] serde_json::Error),
    #[error("Unexpected authentication response")]
    UnrecognisedAuthenticationPage,
}

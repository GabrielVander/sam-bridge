use thiserror::Error;

use crate::portal::adapters::sam_pages::{SamStudent, StudentLessonsPage};

pub trait SamClient: Send + Sync {
    fn login(&self, credentials: &SamCredentials) -> Result<LoginOutcome, SamClientError>;

    fn students(&self) -> Result<Vec<SamStudent>, SamClientError>;

    fn student_lessons(&self, student_id: &str) -> Result<StudentLessonsPage, SamClientError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginOutcome {
    Authenticated,
    Rejected,
}

pub struct SamCredentials {
    pub login: String,
    pub password: String,
}

#[derive(Error, Debug)]
pub enum SamClientError {
    #[error("Request failed")]
    RequestError {
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    #[error("Unexpected response")]
    UnexpectedResponse {
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    #[error("Session expired")]
    SessionExpired,
}

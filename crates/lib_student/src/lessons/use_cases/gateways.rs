use thiserror::Error;

use crate::lessons::{MusicianProfile, StudentLessons};
use crate::musician::StudentId;

pub trait StudentLessonsGateway: Send + Sync {
    fn get_all_for_student_with_id(
        &self,
        id: &StudentId,
    ) -> Result<StudentLessons, StudentLessonsGatewayError>;
}

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum StudentLessonsGatewayError {
    #[error("Unable to retrieve student lessons: {details}")]
    Transient { details: String },
    #[error("Unable to retrieve student lessons: {details}")]
    UnexpectedResponse { details: String },
    #[error("Unable to retrieve student lessons: {details}")]
    SessionExpired { details: String },
}

pub trait MusicianProfileGateway: Send + Sync {
    fn get_by_id(&self, id: &StudentId) -> Result<MusicianProfile, MusicianProfileGatewayError>;
}

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum MusicianProfileGatewayError {
    #[error("no student found with the given id")]
    NotFound,
    #[error("student is not a musician")]
    NotAMusician,
    #[error("Unable to retrieve student profile: {details}")]
    Transient { details: String },
    #[error("Unable to retrieve student profile: {details}")]
    UnexpectedResponse { details: String },
    #[error("Unable to retrieve student profile: {details}")]
    SessionExpired { details: String },
}

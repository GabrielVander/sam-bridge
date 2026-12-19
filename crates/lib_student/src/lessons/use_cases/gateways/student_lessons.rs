use thiserror::Error;

use crate::lessons::StudentLessons;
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

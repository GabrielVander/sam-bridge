use thiserror::Error;

use crate::lessons::StudentProfile;
use crate::musician::StudentId;

pub trait MusicianProfileGateway: Send + Sync {
    fn get_by_id(&self, id: &StudentId) -> Result<StudentProfile, MusicianProfileGatewayError>;
}

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum MusicianProfileGatewayError {
    #[error("no student found with the given id")]
    NotFound,
    #[error("Unable to retrieve student profile: {details}")]
    Transient { details: String },
    #[error("Unable to retrieve student profile: {details}")]
    UnexpectedResponse { details: String },
    #[error("Unable to retrieve student profile: {details}")]
    SessionExpired { details: String },
}

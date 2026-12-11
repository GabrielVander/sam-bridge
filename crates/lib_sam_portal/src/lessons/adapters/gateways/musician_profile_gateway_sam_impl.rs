use std::sync::Arc;

use lib_student::{
    MusicianProfile, MusicianProfileGateway, MusicianProfileGatewayError, StudentId, StudentProfile,
};

use crate::portal::adapters::diagnostics::error_chain;
use crate::portal::adapters::musician_vocabulary::{
    MUSICIAN_ROLE, parse_instrument, parse_musician_level,
};
use crate::portal::adapters::sam_client::{SamClient, SamClientError};
use crate::portal::adapters::sam_pages::SamStudent;

pub struct MusicianProfileGatewaySamImpl {
    client: Arc<dyn SamClient>,
}

impl MusicianProfileGatewaySamImpl {
    pub fn new(client: Arc<dyn SamClient>) -> Self {
        Self { client }
    }
}

impl MusicianProfileGateway for MusicianProfileGatewaySamImpl {
    fn get_by_id(&self, id: &StudentId) -> Result<StudentProfile, MusicianProfileGatewayError> {
        let sam_students: Vec<SamStudent> = self.client.students()?;

        let sam_student: SamStudent = sam_students
            .into_iter()
            .find(|student| student.id == id.as_str())
            .ok_or(MusicianProfileGatewayError::NotFound)?;

        if sam_student.role != MUSICIAN_ROLE {
            return Ok(StudentProfile::NotAMusician);
        }

        Ok(StudentProfile::Musician(MusicianProfile {
            level: parse_musician_level(&sam_student.level),
            instrument: parse_instrument(&sam_student.instrument),
        }))
    }
}

impl From<SamClientError> for MusicianProfileGatewayError {
    fn from(error: SamClientError) -> Self {
        let details: String = error_chain(&error);

        match error {
            SamClientError::RequestError { .. } => Self::Transient { details },
            SamClientError::UnexpectedResponse { .. } => Self::UnexpectedResponse { details },
            SamClientError::SessionExpired => Self::SessionExpired { details },
        }
    }
}

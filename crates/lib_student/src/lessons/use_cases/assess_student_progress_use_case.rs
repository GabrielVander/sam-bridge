use std::sync::Arc;

use thiserror::Error;

use crate::lessons::{
    AssessError, MusicianProfile, MusicianProfileGateway, MusicianProfileGatewayError,
    ProgressAssessment, ProgressionLevel, StudentLessons, StudentLessonsGateway,
    StudentLessonsGatewayError, StudentProfile, assess,
};
use crate::musician::StudentId;

#[derive(Clone)]
pub struct AssessStudentProgressUseCase {
    profile_gateway: Arc<dyn MusicianProfileGateway>,
    lessons_gateway: Arc<dyn StudentLessonsGateway>,
}

impl AssessStudentProgressUseCase {
    pub fn new(
        profile_gateway: Arc<dyn MusicianProfileGateway>,
        lessons_gateway: Arc<dyn StudentLessonsGateway>,
    ) -> Self {
        Self {
            profile_gateway,
            lessons_gateway,
        }
    }

    pub fn execute(
        &self,
        student_id: &StudentId,
    ) -> Result<ProgressOutcome, AssessStudentProgressError> {
        let profile: MusicianProfile = match self.profile_gateway.get_by_id(student_id)? {
            StudentProfile::Musician(profile) => profile,
            StudentProfile::NotAMusician => return Ok(ProgressOutcome::NotAMusician),
        };
        let Some(instrument) = profile.instrument else {
            return Ok(ProgressOutcome::NoInstrumentAssigned);
        };

        let lessons: StudentLessons = self
            .lessons_gateway
            .get_all_for_student_with_id(student_id)?;

        let assigned_level: ProgressionLevel = match ProgressionLevel::reached_at(profile.level) {
            Ok(level) => level,
            Err(raw) => return Ok(ProgressOutcome::UnknownLevel(raw)),
        };

        Ok(ProgressOutcome::Assessed(assess(
            assigned_level,
            instrument,
            &lessons.msa,
            &lessons.method,
        )?))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ProgressOutcome {
    Assessed(ProgressAssessment),
    NoInstrumentAssigned,
    NotAMusician,
    UnknownLevel(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AssessStudentProgressError {
    #[error(transparent)]
    Profile(#[from] MusicianProfileGatewayError),
    #[error(transparent)]
    Lessons(#[from] StudentLessonsGatewayError),
    #[error(transparent)]
    Assessment(#[from] AssessError),
}

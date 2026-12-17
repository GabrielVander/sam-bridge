use std::sync::Arc;

use lib_student::{MusicianLevel, Student, StudentGateway, StudentLessonsGateway, StudentPosition};
use lib_test_request::{
    MusicianStage, StudentId, StudentRecord, StudentRecordGateway, StudentRecordGatewayError,
};

pub struct StudentRecordFromSam {
    students: Arc<dyn StudentGateway>,
    lessons: Arc<dyn StudentLessonsGateway>,
}

impl StudentRecordFromSam {
    #[must_use]
    pub fn new(students: Arc<dyn StudentGateway>, lessons: Arc<dyn StudentLessonsGateway>) -> Self {
        Self { students, lessons }
    }
}

impl StudentRecordGateway for StudentRecordFromSam {
    fn record_of(&self, student: &StudentId) -> Result<StudentRecord, StudentRecordGatewayError> {
        let _ = &self.lessons;
        let listed: Student = self
            .students
            .get_available_records()
            .map_err(|_| StudentRecordGatewayError::UnexpectedResponse {
                details: String::new(),
            })?
            .into_iter()
            .find(|listed| listed.id.as_str() == student.as_str())
            .ok_or_else(|| StudentRecordGatewayError::UnexpectedResponse {
                details: String::new(),
            })?;

        Ok(StudentRecord {
            name: listed.name,
            congregation: listed.location,
            stage: stage_of(&listed.position),
            instrument: None,
            method: None,
        })
    }
}

const fn stage_of(position: &StudentPosition) -> MusicianStage {
    match position {
        StudentPosition::Musician { level, .. } => match level {
            MusicianLevel::Candidate | MusicianLevel::Practice => {
                MusicianStage::PreparingForYouthMeeting
            }
            MusicianLevel::YouthService | MusicianLevel::YouthServicePractice => {
                MusicianStage::PlaysInYouthMeeting
            }
            MusicianLevel::OfficialService | MusicianLevel::Officialized => {
                MusicianStage::PlaysInOfficialService
            }
            MusicianLevel::Unknown(_) => MusicianStage::Unknown,
        },
        StudentPosition::Organist { .. }
        | StudentPosition::GemSecretary
        | StudentPosition::Unknown(_) => MusicianStage::Unknown,
    }
}

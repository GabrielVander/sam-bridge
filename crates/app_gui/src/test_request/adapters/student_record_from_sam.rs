use std::sync::Arc;

use lib_student::Student;
use lib_student::{StudentGateway, StudentLessonsGateway};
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
            stage: MusicianStage::Unknown,
            instrument: None,
            method: None,
        })
    }
}

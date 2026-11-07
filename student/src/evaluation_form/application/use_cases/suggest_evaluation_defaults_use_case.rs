use std::sync::Arc;

use crate::evaluation_form::{
    application::use_cases::{EvaluationFormError, find_student::find_student},
    domain::entities::TestType,
};
use crate::roster::application::gateways::StudentGateway;
use crate::roster::domain::entities::{Student, StudentPosition};
use crate::shared::domain::entities::{MusicianLevel, StudentId};

#[derive(Clone)]
pub struct SuggestEvaluationDefaultsUseCase {
    student_gateway: Arc<dyn StudentGateway>,
}

impl SuggestEvaluationDefaultsUseCase {
    pub fn new(student_gateway: Arc<dyn StudentGateway>) -> Self {
        Self { student_gateway }
    }

    pub fn execute(&self, id: &StudentId) -> Result<Option<TestType>, EvaluationFormError> {
        let student: Student = find_student(self.student_gateway.as_ref(), id)?;

        Ok(next_test_type(&student.position))
    }
}

const fn next_test_type(position: &StudentPosition) -> Option<TestType> {
    match position {
        StudentPosition::Musician { level, .. } => next_test_type_after(level),
        StudentPosition::Organist { .. }
        | StudentPosition::GemSecretary
        | StudentPosition::Unknown(_) => None,
    }
}

const fn next_test_type_after(level: &MusicianLevel) -> Option<TestType> {
    match level {
        MusicianLevel::Candidate | MusicianLevel::Practice => Some(TestType::YouthService),
        MusicianLevel::YouthService | MusicianLevel::YouthServicePractice => {
            Some(TestType::OfficialService)
        }
        MusicianLevel::OfficialService => Some(TestType::Officialization),
        MusicianLevel::Officialized | MusicianLevel::Unknown(_) => None,
    }
}

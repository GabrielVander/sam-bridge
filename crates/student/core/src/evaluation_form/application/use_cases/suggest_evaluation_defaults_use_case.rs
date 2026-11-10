use std::sync::Arc;

use crate::evaluation_form::{
    application::use_cases::{EvaluationFormError, find_student::find_student},
    domain::entities::{EvaluationDefaults, TestType},
};
use crate::lessons::application::gateways::StudentLessonsGateway;
use crate::lessons::domain::entities::Lesson;
use crate::musician::domain::entities::{MusicianLevel, StudentId};
use crate::roster::application::gateways::StudentGateway;
use crate::roster::domain::entities::{Student, StudentPosition};

const METHOD_TITLE_SEPARATOR: &str = " - ";

#[derive(Clone)]
pub struct SuggestEvaluationDefaultsUseCase {
    student_gateway: Arc<dyn StudentGateway>,
    lessons_gateway: Arc<dyn StudentLessonsGateway>,
}

impl SuggestEvaluationDefaultsUseCase {
    pub fn new(
        student_gateway: Arc<dyn StudentGateway>,
        lessons_gateway: Arc<dyn StudentLessonsGateway>,
    ) -> Self {
        Self {
            student_gateway,
            lessons_gateway,
        }
    }

    pub fn execute(&self, id: &StudentId) -> Result<EvaluationDefaults, EvaluationFormError> {
        let student: Student = find_student(self.student_gateway.as_ref(), id)?;

        Ok(EvaluationDefaults {
            test_type: next_test_type(&student.position),
            method_name: self.latest_method_name(id),
        })
    }

    fn latest_method_name(&self, id: &StudentId) -> Option<String> {
        self.lessons_gateway
            .get_all_for_student_with_id(id)
            .ok()?
            .method
            .into_iter()
            .filter(|lesson| lesson.method.is_some())
            .max_by_key(|lesson| lesson.date)
            .as_ref()
            .and_then(method_name_of)
    }
}

fn method_name_of(lesson: &Lesson) -> Option<String> {
    let book_name = lesson.method_books.first().map(|book| book.name());
    let title_start = lesson
        .method
        .as_deref()
        .and_then(|title| title.split(METHOD_TITLE_SEPARATOR).next());

    book_name.or(title_start).map(str::to_owned)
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

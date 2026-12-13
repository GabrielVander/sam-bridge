use std::sync::Arc;

use lib_student::{
    Lesson, Range, RetrieveStudentLessonsUseCase, StudentId, StudentLessons, StudentLessonsGateway,
    StudentLessonsGatewayError,
};
use pretty_assertions::assert_eq;

const STUDENT_ID: &str = "500132";

#[test]
fn the_students_msa_and_method_lessons_are_retrieved() {
    let lessons = StudentLessons {
        msa: vec![Lesson {
            phase: Some(Range::single("4.5".to_owned())),
            ..Lesson::default()
        }],
        method: vec![Lesson {
            page: Some(Range::single("12".to_owned())),
            ..Lesson::default()
        }],
    };

    let result = retrieve_from(Ok(lessons.clone()));

    assert_eq!(result, Ok(lessons));
}

#[test]
fn a_failure_to_retrieve_lessons_keeps_its_reason() {
    let connection_refused = StudentLessonsGatewayError::Transient {
        details: "connection refused".to_owned(),
    };

    let result = retrieve_from(Err(connection_refused.clone()));

    assert_eq!(result, Err(connection_refused));
}

fn retrieve_from(
    answer: Result<StudentLessons, StudentLessonsGatewayError>,
) -> Result<StudentLessons, StudentLessonsGatewayError> {
    RetrieveStudentLessonsUseCase::new(Arc::new(FakeSam(answer)))
        .execute(&StudentId::new(STUDENT_ID.to_owned()))
}

struct FakeSam(Result<StudentLessons, StudentLessonsGatewayError>);

impl StudentLessonsGateway for FakeSam {
    fn get_all_for_student_with_id(
        &self,
        id: &StudentId,
    ) -> Result<StudentLessons, StudentLessonsGatewayError> {
        assert_eq!(id, &StudentId::new(STUDENT_ID.to_owned()));
        self.0.clone()
    }
}

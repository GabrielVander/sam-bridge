use std::sync::Arc;

use chrono::NaiveDate;
use lib_shared_kernel::failure_kind::FailureKind;
use lib_student::evaluation_form::{
    EvaluationDefaults, EvaluationFormError, SuggestEvaluationDefaultsUseCase, TestType,
};
use lib_student::lessons::{Lesson, MethodBook, StudentLessons, StudentLessonsGatewayError};
use lib_student::musician::{Instrument, MusicianLevel, StudentId};
use lib_student::roster::{Location, OrganistLevel, Student, StudentGatewayError, StudentPosition};
use pretty_assertions::assert_eq;

#[path = "support/helpers.rs"]
mod support;
use support::{FakeStudentGateway, FakeStudentLessonsGateway};

#[test]
fn positions_with_no_next_test_on_the_form_suggest_nothing() {
    let positions = [
        musician(MusicianLevel::Officialized),
        musician(MusicianLevel::Unknown("EXOTIC".to_owned())),
        StudentPosition::Organist {
            level: OrganistLevel::Candidate,
        },
        StudentPosition::GemSecretary,
        StudentPosition::Unknown("OTHER".to_owned()),
    ];

    for position in positions {
        assert_eq!(suggestion_for(position), Ok(None));
    }
}

#[test]
fn a_student_missing_from_the_records_is_not_found() {
    let result = defaults_given(Ok(vec![]), Ok(StudentLessons::default()));

    assert_eq!(result, Err(EvaluationFormError::StudentNotFound));
}

#[test]
fn a_failure_to_retrieve_students_is_propagated() {
    let error = StudentGatewayError::UnableToPerformOperation {
        kind: FailureKind::Transient,
        details: "offline".to_owned(),
    };

    let result = defaults_given(Err(error.clone()), Ok(StudentLessons::default()));

    assert_eq!(result, Err(EvaluationFormError::Students(error)));
}

#[test]
fn a_musician_is_suggested_the_test_after_their_level() {
    let suggestions = [
        (MusicianLevel::Candidate, TestType::YouthService),
        (MusicianLevel::Practice, TestType::YouthService),
        (MusicianLevel::YouthService, TestType::OfficialService),
        (
            MusicianLevel::YouthServicePractice,
            TestType::OfficialService,
        ),
        (MusicianLevel::OfficialService, TestType::Officialization),
    ];

    for (level, test_type) in suggestions {
        assert_eq!(suggestion_for(musician(level)), Ok(Some(test_type)));
    }
}

#[test]
fn the_method_of_the_latest_lesson_is_suggested() {
    let lessons = StudentLessons {
        msa: vec![],
        method: vec![
            method_lesson((2026, 1, 10), MethodBook::Pares),
            method_lesson((2026, 9, 3), MethodBook::Galli),
            method_lesson((2026, 5, 20), MethodBook::AlmeidaDiasFlute),
        ],
    };

    assert_eq!(method_given(lessons), Some("GALLI".to_owned()));
}

#[test]
fn an_undated_lesson_never_counts_as_the_latest() {
    let lessons = StudentLessons {
        msa: vec![],
        method: vec![
            Lesson {
                date: None,
                ..method_lesson((2026, 1, 1), MethodBook::Pares)
            },
            method_lesson((2020, 1, 1), MethodBook::Galli),
        ],
    };

    assert_eq!(method_given(lessons), Some("GALLI".to_owned()));
}

#[test]
fn no_method_is_suggested_without_lessons() {
    assert_eq!(method_given(StudentLessons::default()), None);
}

#[test]
fn lessons_that_cannot_be_loaded_only_leave_the_method_blank() {
    let result = defaults_given(
        Ok(vec![student(StudentPosition::GemSecretary)]),
        Err(StudentLessonsGatewayError::UnableToPerformOperation {
            kind: FailureKind::Transient,
            details: "offline".to_owned(),
        }),
    );

    assert_eq!(result.map(|defaults| defaults.method_name), Ok(None));
}

#[test]
fn an_unrecognised_method_is_named_by_the_start_of_its_title() {
    let lessons = StudentLessons {
        msa: vec![],
        method: vec![Lesson {
            method: Some("ARBAN - METODO COMPLETO - TROMPETE".to_owned()),
            method_books: vec![],
            ..method_lesson((2026, 1, 1), MethodBook::Galli)
        }],
    };

    assert_eq!(method_given(lessons), Some("ARBAN".to_owned()));
}

#[test]
fn lessons_that_name_no_method_are_passed_over() {
    let lessons = StudentLessons {
        msa: vec![],
        method: vec![
            method_lesson((2026, 1, 1), MethodBook::Galli),
            Lesson {
                method: None,
                method_books: vec![],
                ..method_lesson((2026, 9, 1), MethodBook::Pares)
            },
        ],
    };

    assert_eq!(method_given(lessons), Some("GALLI".to_owned()));
}

fn suggestion_for(position: StudentPosition) -> Result<Option<TestType>, EvaluationFormError> {
    defaults_given(Ok(vec![student(position)]), Ok(StudentLessons::default()))
        .map(|defaults| defaults.test_type)
}

fn defaults_given(
    students: Result<Vec<Student>, StudentGatewayError>,
    lessons: Result<StudentLessons, StudentLessonsGatewayError>,
) -> Result<EvaluationDefaults, EvaluationFormError> {
    SuggestEvaluationDefaultsUseCase::new(
        Arc::new(FakeStudentGateway::returning(students)),
        Arc::new(FakeStudentLessonsGateway::returning(lessons)),
    )
    .execute(&StudentId::new("1".to_owned()))
}

fn student(position: StudentPosition) -> Student {
    Student {
        id: StudentId::new("1".to_owned()),
        name: "Ana".to_owned(),
        position,
        location: Location {
            description: String::new(),
            congregation: String::new(),
            municipality: String::new(),
        },
    }
}

const fn musician(level: MusicianLevel) -> StudentPosition {
    StudentPosition::Musician {
        level,
        instrument: Some(Instrument::Viola),
    }
}

fn method_given(lessons: StudentLessons) -> Option<String> {
    defaults_given(
        Ok(vec![student(StudentPosition::GemSecretary)]),
        Ok(lessons),
    )
    .ok()?
    .method_name
}

fn method_lesson((year, month, day): (i32, u32, u32), book: MethodBook) -> Lesson {
    Lesson {
        date: NaiveDate::from_ymd_opt(year, month, day),
        method: Some("Anything".to_owned()),
        method_books: vec![book],
        ..Lesson::default()
    }
}

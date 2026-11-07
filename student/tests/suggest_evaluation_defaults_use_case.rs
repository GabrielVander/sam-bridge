use std::sync::Arc;

use pretty_assertions::assert_eq;
use student::application::gateways::{FailureKind, StudentGateway, StudentGatewayError};
use student::application::use_cases::{EvaluationFormError, SuggestEvaluationDefaultsUseCase};
use student::domain::entities::{
    Instrument, Location, MusicianLevel, OrganistLevel, Student, StudentId, StudentPosition,
    TestType,
};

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
    let result =
        SuggestEvaluationDefaultsUseCase::new(Arc::new(FakeStudentGateway { result: Ok(vec![]) }))
            .execute(&StudentId::new("1".to_owned()));

    assert_eq!(result, Err(EvaluationFormError::StudentNotFound));
}

#[test]
fn a_failure_to_retrieve_students_is_propagated() {
    let error = StudentGatewayError::UnableToPerformOperation {
        kind: FailureKind::Transient,
        details: "offline".to_owned(),
    };

    let result = SuggestEvaluationDefaultsUseCase::new(Arc::new(FakeStudentGateway {
        result: Err(error.clone()),
    }))
    .execute(&StudentId::new("1".to_owned()));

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

fn suggestion_for(position: StudentPosition) -> Result<Option<TestType>, EvaluationFormError> {
    SuggestEvaluationDefaultsUseCase::new(Arc::new(FakeStudentGateway {
        result: Ok(vec![Student {
            id: StudentId::new("1".to_owned()),
            name: "Ana".to_owned(),
            position,
            location: Location {
                description: String::new(),
                congregation: String::new(),
                municipality: String::new(),
            },
        }]),
    }))
    .execute(&StudentId::new("1".to_owned()))
}

const fn musician(level: MusicianLevel) -> StudentPosition {
    StudentPosition::Musician {
        level,
        instrument: Some(Instrument::Viola),
    }
}

struct FakeStudentGateway {
    result: Result<Vec<Student>, StudentGatewayError>,
}

impl StudentGateway for FakeStudentGateway {
    fn get_available_records(&self) -> Result<Vec<Student>, StudentGatewayError> {
        self.result.clone()
    }
}

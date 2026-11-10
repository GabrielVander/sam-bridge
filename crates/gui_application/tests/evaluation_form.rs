use std::sync::Arc;

use chrono::NaiveDate;
use gui_application::api::error_report::{ErrorKindDto, ErrorReportDto};
use gui_application::api::evaluation_form::{
    EvaluationDto, GenerateEvaluationFormOutcomeDto, SuggestEvaluationDefaultsOutcomeDto,
    TestTypeDto,
};
use gui_application::api::lessons::DateDto;
use pretty_assertions::assert_eq;
use student::application::gateways::{
    EvaluationFormGatewayError, FailureKind, StudentGatewayError,
};
use student::domain::entities::{
    Evaluation, EvaluationFormDetails, EvaluationFormDocument, Lesson, Location, MusicianLevel,
    Student, StudentId, StudentLessons, StudentPosition, TestType,
};

#[path = "support/helpers.rs"]
mod support;
use support::FakeSam;

#[test]
fn the_generated_form_crosses_the_bridge() {
    let result = generate(
        Ok(vec![student("1")]),
        Ok(EvaluationFormDocument {
            file_name: "ANA - FICHA.pdf".to_owned(),
            pdf_bytes: vec![1, 2, 3],
        }),
    );

    assert_eq!(
        result,
        GenerateEvaluationFormOutcomeDto::Success {
            file_name: "ANA - FICHA.pdf".to_owned(),
            pdf_bytes: vec![1, 2, 3],
        }
    );
}

#[test]
fn a_failure_to_list_students_keeps_its_kind_and_details() {
    let result = generate(
        Err(StudentGatewayError::UnableToPerformOperation {
            kind: FailureKind::SessionExpired,
            details: "signed out".to_owned(),
        }),
        Ok(document()),
    );

    assert_eq!(
        result,
        GenerateEvaluationFormOutcomeDto::Failure {
            report: ErrorReportDto {
                kind: ErrorKindDto::SessionExpired,
                details: "signed out".to_owned(),
            }
        }
    );
}

#[test]
fn a_student_no_longer_listed_is_an_unexpected_response() {
    let result = generate(Ok(vec![student("another")]), Ok(document()));

    assert_eq!(
        result,
        GenerateEvaluationFormOutcomeDto::Failure {
            report: ErrorReportDto {
                kind: ErrorKindDto::UnexpectedResponse,
                details: "The student is not among the available records".to_owned(),
            }
        }
    );
}

#[test]
fn a_failure_to_render_is_reported_with_its_details() {
    let result = generate(
        Ok(vec![student("1")]),
        Err(EvaluationFormGatewayError::UnableToRender {
            details: "corrupt template".to_owned(),
        }),
    );

    assert_eq!(
        result,
        GenerateEvaluationFormOutcomeDto::Failure {
            report: ErrorReportDto {
                kind: ErrorKindDto::Unknown,
                details: "Unable to render the evaluation form: corrupt template".to_owned(),
            }
        }
    );
}

#[test]
fn the_chosen_date_and_evaluation_reach_the_form() {
    let evaluations = [
        (
            EvaluationDto::Test {
                test_type: TestTypeDto::YouthService,
                practical_only: true,
                method_name: "GALLI".to_owned(),
            },
            Evaluation::Test {
                test_type: TestType::YouthService,
                practical_only: true,
                method_name: "GALLI".to_owned(),
            },
        ),
        (
            EvaluationDto::Test {
                test_type: TestTypeDto::OfficialService,
                practical_only: false,
                method_name: "GALLI".to_owned(),
            },
            Evaluation::Test {
                test_type: TestType::OfficialService,
                practical_only: false,
                method_name: "GALLI".to_owned(),
            },
        ),
        (
            EvaluationDto::Test {
                test_type: TestTypeDto::Officialization,
                practical_only: false,
                method_name: "GALLI".to_owned(),
            },
            Evaluation::Test {
                test_type: TestType::Officialization,
                practical_only: false,
                method_name: "GALLI".to_owned(),
            },
        ),
        (
            EvaluationDto::Test {
                test_type: TestTypeDto::Exchange,
                practical_only: false,
                method_name: "GALLI".to_owned(),
            },
            Evaluation::Test {
                test_type: TestType::Exchange,
                practical_only: false,
                method_name: "GALLI".to_owned(),
            },
        ),
        (
            EvaluationDto::Test {
                test_type: TestTypeDto::Return,
                practical_only: false,
                method_name: "GALLI".to_owned(),
            },
            Evaluation::Test {
                test_type: TestType::Return,
                practical_only: false,
                method_name: "GALLI".to_owned(),
            },
        ),
        (EvaluationDto::MsaConclusion, Evaluation::MsaConclusion),
    ];

    for (dto, evaluation) in evaluations {
        let rendered = Arc::default();

        let _ = FakeSam::default()
            .listing(Ok(vec![student("1")]))
            .recording_renders_in(Arc::clone(&rendered))
            .build()
            .generate_evaluation_form("1".to_owned(), date(2026, 11, 7), dto);

        let details: Option<EvaluationFormDetails> = rendered.lock().unwrap().clone();
        let details = details.unwrap();
        assert_eq!(details.evaluation, evaluation);
        assert_eq!(
            details.test_date,
            NaiveDate::from_ymd_opt(2026, 11, 7).unwrap()
        );
    }
}

#[test]
fn an_impossible_test_date_is_reported_instead_of_rendered() {
    let result = FakeSam::default()
        .listing(Ok(vec![student("1")]))
        .build()
        .generate_evaluation_form("1".to_owned(), date(2026, 2, 31), a_test());

    assert_eq!(
        result,
        GenerateEvaluationFormOutcomeDto::Failure {
            report: ErrorReportDto {
                kind: ErrorKindDto::Unknown,
                details: "The test date is not a date on the calendar".to_owned(),
            }
        }
    );
}

#[test]
fn every_suggested_test_type_crosses_the_bridge() {
    let suggestions = [
        (MusicianLevel::Practice, Some(TestTypeDto::YouthService)),
        (
            MusicianLevel::YouthService,
            Some(TestTypeDto::OfficialService),
        ),
        (
            MusicianLevel::OfficialService,
            Some(TestTypeDto::Officialization),
        ),
        (MusicianLevel::Officialized, None),
    ];

    for (level, test_type) in suggestions {
        let result = FakeSam::default()
            .listing(Ok(vec![Student {
                position: StudentPosition::Musician {
                    level,
                    instrument: None,
                },
                ..student("1")
            }]))
            .build()
            .suggest_evaluation_defaults("1".to_owned());

        assert_eq!(
            result,
            SuggestEvaluationDefaultsOutcomeDto::Success {
                test_type,
                method_name: None,
            }
        );
    }
}

#[test]
fn every_test_type_maps_to_its_bridge_type() {
    let test_types = [
        (TestType::YouthService, TestTypeDto::YouthService),
        (TestType::OfficialService, TestTypeDto::OfficialService),
        (TestType::Officialization, TestTypeDto::Officialization),
        (TestType::Exchange, TestTypeDto::Exchange),
        (TestType::Return, TestTypeDto::Return),
    ];

    for (test_type, dto) in test_types {
        assert_eq!(TestTypeDto::from(test_type), dto);
    }
}

#[test]
fn the_suggested_method_crosses_the_bridge() {
    let result = FakeSam::default()
        .listing(Ok(vec![student("1")]))
        .teaching(Ok(StudentLessons {
            msa: vec![],
            method: vec![Lesson {
                method: Some("GALLI - FLAUTA".to_owned()),
                ..Lesson::default()
            }],
        }))
        .build()
        .suggest_evaluation_defaults("1".to_owned());

    assert_eq!(
        result,
        SuggestEvaluationDefaultsOutcomeDto::Success {
            test_type: None,
            method_name: Some("GALLI".to_owned()),
        }
    );
}

#[test]
fn a_failure_to_suggest_is_reported() {
    let result = FakeSam::default()
        .build()
        .suggest_evaluation_defaults("1".to_owned());

    assert_eq!(
        result,
        SuggestEvaluationDefaultsOutcomeDto::Failure {
            report: ErrorReportDto {
                kind: ErrorKindDto::UnexpectedResponse,
                details: "The student is not among the available records".to_owned(),
            }
        }
    );
}

fn generate(
    students: Result<Vec<Student>, StudentGatewayError>,
    rendering: Result<EvaluationFormDocument, EvaluationFormGatewayError>,
) -> GenerateEvaluationFormOutcomeDto {
    FakeSam::default()
        .listing(students)
        .rendering(rendering)
        .build()
        .generate_evaluation_form("1".to_owned(), date(2026, 11, 7), a_test())
}

const fn date(year: i32, month: u32, day: u32) -> DateDto {
    DateDto { year, month, day }
}

fn a_test() -> EvaluationDto {
    EvaluationDto::Test {
        test_type: TestTypeDto::OfficialService,
        practical_only: false,
        method_name: "GALLI".to_owned(),
    }
}

const fn document() -> EvaluationFormDocument {
    EvaluationFormDocument {
        file_name: String::new(),
        pdf_bytes: Vec::new(),
    }
}

fn student(id: &str) -> Student {
    Student {
        id: StudentId::new(id.to_owned()),
        name: "Ana".to_owned(),
        position: StudentPosition::GemSecretary,
        location: Location {
            description: "Centro".to_owned(),
            congregation: "Centro".to_owned(),
            municipality: String::new(),
        },
    }
}

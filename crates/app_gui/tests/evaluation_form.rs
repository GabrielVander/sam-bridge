use std::sync::{Arc, Mutex};

use app_gui::api::error_report::{ErrorKindDto, ErrorReportDto};
use app_gui::api::evaluation_form::{
    EvaluationDto, GenerateEvaluationFormOutcomeDto, SuggestEvaluationDefaultsOutcomeDto,
    TestTypeDto,
};
use app_gui::api::lessons::DateDto;
use lib_student::evaluation_form::{
    CalendarDate, Evaluation, EvaluationFormRenderingError, FormDocument,
    GenerateEvaluationFormUseCase, TestType,
};
use lib_student::gateway_failure::FailureKind;
use lib_student::lessons::{Lesson, StudentLessons};
use lib_student::musician::{MusicianLevel, StudentId};
use lib_student::roster::{Location, Student, StudentGatewayError, StudentPosition};
use pretty_assertions::assert_eq;

#[path = "support/helpers.rs"]
mod support;
use support::{Answering, FakeSam, RecordingRenderer};

#[test]
fn the_generated_form_crosses_the_bridge() {
    let result = generate(Ok(vec![student("1")]), Ok(vec![1, 2, 3]));

    assert_eq!(
        result,
        GenerateEvaluationFormOutcomeDto::Success {
            file_name: "ANA - FICHA DE AVALIAÇÃO.pdf".to_owned(),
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
        Ok(Vec::new()),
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
    let result = generate(Ok(vec![student("another")]), Ok(Vec::new()));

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
        Err(EvaluationFormRenderingError::UnableToRender {
            details: "unreadable font".to_owned(),
        }),
    );

    assert_eq!(
        result,
        GenerateEvaluationFormOutcomeDto::Failure {
            report: ErrorReportDto {
                kind: ErrorKindDto::Unknown,
                details: "Unable to render the evaluation form: unreadable font".to_owned(),
            }
        }
    );
}

#[test]
fn the_chosen_evaluation_reaches_the_form() {
    let evaluations = [
        test_pair(TestTypeDto::YouthService, TestType::YouthService, true),
        test_pair(
            TestTypeDto::OfficialService,
            TestType::OfficialService,
            false,
        ),
        test_pair(
            TestTypeDto::Officialization,
            TestType::Officialization,
            false,
        ),
        test_pair(TestTypeDto::Exchange, TestType::Exchange, false),
        test_pair(TestTypeDto::Return, TestType::Return, false),
        (EvaluationDto::MsaConclusion, Evaluation::MsaConclusion),
    ];

    for (dto, evaluation) in evaluations {
        assert_eq!(
            rendered_for(date(2026, 11, 7), dto),
            composed_directly(calendar_date(2026, 11, 7), evaluation)
        );
    }
}

#[test]
fn the_chosen_date_reaches_the_form() {
    let (dto, evaluation) = test_pair(TestTypeDto::Return, TestType::Return, false);

    assert_eq!(
        rendered_for(date(2027, 1, 31), dto),
        composed_directly(calendar_date(2027, 1, 31), evaluation)
    );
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
    rendering: Result<Vec<u8>, EvaluationFormRenderingError>,
) -> GenerateEvaluationFormOutcomeDto {
    FakeSam::default()
        .listing(students)
        .rendering(rendering)
        .build()
        .generate_evaluation_form("1".to_owned(), date(2026, 11, 7), a_test())
}

fn rendered_for(test_date: DateDto, evaluation: EvaluationDto) -> Option<FormDocument> {
    let rendered: Arc<Mutex<Option<FormDocument>>> = Arc::default();

    let _ = FakeSam::default()
        .listing(Ok(vec![student("1")]))
        .recording_renders_in(Arc::clone(&rendered))
        .build()
        .generate_evaluation_form("1".to_owned(), test_date, evaluation);

    rendered.lock().ok()?.clone()
}

/// The form the student context composes for the domain's own evaluation and date.
fn composed_directly(test_date: CalendarDate, evaluation: Evaluation) -> Option<FormDocument> {
    let rendered: Arc<Mutex<Option<FormDocument>>> = Arc::default();

    let _ = GenerateEvaluationFormUseCase::new(
        Arc::new(Answering(Ok(vec![student("1")]))),
        Arc::new(RecordingRenderer {
            result: Ok(Vec::new()),
            rendered: Arc::clone(&rendered),
        }),
    )
    .execute(&StudentId::new("1".to_owned()), test_date, evaluation);

    rendered.lock().ok()?.clone()
}

fn test_pair(
    dto: TestTypeDto,
    test_type: TestType,
    practical_only: bool,
) -> (EvaluationDto, Evaluation) {
    (
        EvaluationDto::Test {
            test_type: dto,
            practical_only,
            method_name: "GALLI".to_owned(),
        },
        Evaluation::Test {
            test_type,
            practical_only,
            method_name: "GALLI".to_owned(),
        },
    )
}

const fn date(year: i32, month: u32, day: u32) -> DateDto {
    DateDto { year, month, day }
}

const fn calendar_date(year: i32, month: u32, day: u32) -> CalendarDate {
    CalendarDate { year, month, day }
}

fn a_test() -> EvaluationDto {
    EvaluationDto::Test {
        test_type: TestTypeDto::OfficialService,
        practical_only: false,
        method_name: "GALLI".to_owned(),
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

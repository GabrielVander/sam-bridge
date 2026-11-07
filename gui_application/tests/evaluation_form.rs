use gui_application::api::error_report::{ErrorKindDto, ErrorReportDto};
use gui_application::api::evaluation_form::GenerateEvaluationFormOutcomeDto;
use pretty_assertions::assert_eq;
use student::application::gateways::{
    EvaluationFormGatewayError, FailureKind, StudentGatewayError,
};
use student::domain::entities::{
    EvaluationFormDocument, Location, Student, StudentId, StudentPosition,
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

fn generate(
    students: Result<Vec<Student>, StudentGatewayError>,
    rendering: Result<EvaluationFormDocument, EvaluationFormGatewayError>,
) -> GenerateEvaluationFormOutcomeDto {
    FakeSam::default()
        .listing(students)
        .rendering(rendering)
        .build()
        .generate_evaluation_form("1".to_owned())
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

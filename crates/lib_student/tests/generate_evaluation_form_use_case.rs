use std::sync::{Arc, Mutex};

use chrono::NaiveDate;
use lib_shared_kernel::failure_kind::FailureKind;
use lib_student::evaluation_form::{
    CalendarDate, Evaluation, EvaluationFormDetails, EvaluationFormDocument, EvaluationFormError,
    EvaluationFormGateway, EvaluationFormGatewayError, GenerateEvaluationFormUseCase, TestType,
};
use lib_student::musician::{Instrument, MusicianLevel, StudentId};
use lib_student::roster::{Location, OrganistLevel, Student, StudentGatewayError, StudentPosition};
use pretty_assertions::assert_eq;

#[path = "support/helpers.rs"]
mod support;
use support::FakeStudentGateway;

#[test]
fn a_student_missing_from_the_records_is_not_found() {
    let result = generate_for("unknown", Ok(vec![]), Ok(document()));

    assert_eq!(result, Err(EvaluationFormError::StudentNotFound));
}

#[test]
fn a_failure_to_retrieve_students_is_propagated() {
    let error = StudentGatewayError::UnableToPerformOperation {
        kind: FailureKind::Transient,
        details: "offline".to_owned(),
    };

    let result = generate_for("1", Err(error.clone()), Ok(document()));

    assert_eq!(result, Err(EvaluationFormError::Students(error)));
}

#[test]
fn a_failure_to_render_the_form_is_propagated() {
    let error = EvaluationFormGatewayError::UnableToRender {
        details: "corrupt template".to_owned(),
    };

    let result = generate_for("1", Ok(vec![organist("1")]), Err(error.clone()));

    assert_eq!(result, Err(EvaluationFormError::Rendering(error)));
}

#[test]
fn an_impossible_test_date_is_reported_instead_of_rendered() {
    let form_gateway = Arc::new(FakeEvaluationFormGateway::returning(Ok(document())));

    let result = use_case(Ok(vec![organist("1")]), form_gateway.clone()).execute(
        &StudentId::new("1".to_owned()),
        CalendarDate {
            year: 2026,
            month: 2,
            day: 30,
        },
        a_test(),
    );

    assert_eq!(result, Err(EvaluationFormError::InvalidTestDate));
    assert_eq!(form_gateway.rendered(), None);
}

#[test]
fn the_form_carries_the_details_of_the_student_with_the_given_id() {
    let form_gateway = Arc::new(FakeEvaluationFormGateway::returning(Ok(document())));

    let result = use_case(Ok(vec![organist("1"), organist("2")]), form_gateway.clone()).execute(
        &StudentId::new("2".to_owned()),
        test_date(),
        a_test(),
    );

    assert_eq!(result, Ok(document()));
    assert_eq!(
        form_gateway.rendered(),
        Some(EvaluationFormDetails {
            candidate_name: "Maria".to_owned(),
            instrument: None,
            congregation: "Centro".to_owned(),
            municipality: "São Carlos".to_owned(),
            test_date: NaiveDate::from_ymd_opt(2026, 11, 7).unwrap_or_default(),
            evaluation: a_test(),
        })
    );
}

#[test]
fn the_form_of_a_musician_names_their_instrument() {
    let form_gateway = Arc::new(FakeEvaluationFormGateway::returning(Ok(document())));
    let musician = student(
        "1",
        StudentPosition::Musician {
            level: MusicianLevel::Candidate,
            instrument: Some(Instrument::Trumpet),
        },
    );

    let _ = use_case(Ok(vec![musician]), form_gateway.clone()).execute(
        &StudentId::new("1".to_owned()),
        test_date(),
        a_test(),
    );

    assert_eq!(
        form_gateway
            .rendered()
            .and_then(|details| details.instrument),
        Some(Instrument::Trumpet)
    );
}

#[test]
fn an_msa_conclusion_leaves_out_the_instrument_of_a_musician() {
    let form_gateway = Arc::new(FakeEvaluationFormGateway::returning(Ok(document())));
    let musician = student(
        "1",
        StudentPosition::Musician {
            level: MusicianLevel::Candidate,
            instrument: Some(Instrument::Trumpet),
        },
    );

    let _ = use_case(Ok(vec![musician]), form_gateway.clone()).execute(
        &StudentId::new("1".to_owned()),
        test_date(),
        Evaluation::MsaConclusion,
    );

    assert_eq!(
        form_gateway.rendered().map(|details| details.instrument),
        Some(None)
    );
}

fn generate_for(
    id: &str,
    students: Result<Vec<Student>, StudentGatewayError>,
    rendering: Result<EvaluationFormDocument, EvaluationFormGatewayError>,
) -> Result<EvaluationFormDocument, EvaluationFormError> {
    use_case(
        students,
        Arc::new(FakeEvaluationFormGateway::returning(rendering)),
    )
    .execute(&StudentId::new(id.to_owned()), test_date(), a_test())
}

fn use_case(
    students: Result<Vec<Student>, StudentGatewayError>,
    evaluation_form_gateway: Arc<FakeEvaluationFormGateway>,
) -> GenerateEvaluationFormUseCase {
    GenerateEvaluationFormUseCase::new(
        Arc::new(FakeStudentGateway::returning(students)),
        evaluation_form_gateway,
    )
}

const fn test_date() -> CalendarDate {
    CalendarDate {
        year: 2026,
        month: 11,
        day: 7,
    }
}

fn a_test() -> Evaluation {
    Evaluation::Test {
        test_type: TestType::OfficialService,
        practical_only: true,
        method_name: "GALLI".to_owned(),
    }
}

fn document() -> EvaluationFormDocument {
    EvaluationFormDocument {
        file_name: "form.pdf".to_owned(),
        pdf_bytes: vec![1, 2, 3],
    }
}

fn organist(id: &str) -> Student {
    student(
        id,
        StudentPosition::Organist {
            level: OrganistLevel::Candidate,
        },
    )
}

fn student(id: &str, position: StudentPosition) -> Student {
    Student {
        id: StudentId::new(id.to_owned()),
        name: "Maria".to_owned(),
        position,
        location: Location {
            description: "Centro | BR-SP-Araraquara-São Carlos".to_owned(),
            congregation: "Centro".to_owned(),
            municipality: "São Carlos".to_owned(),
        },
    }
}

struct FakeEvaluationFormGateway {
    result: Result<EvaluationFormDocument, EvaluationFormGatewayError>,
    rendered: Mutex<Option<EvaluationFormDetails>>,
}

impl FakeEvaluationFormGateway {
    const fn returning(result: Result<EvaluationFormDocument, EvaluationFormGatewayError>) -> Self {
        Self {
            result,
            rendered: Mutex::new(None),
        }
    }

    fn rendered(&self) -> Option<EvaluationFormDetails> {
        self.rendered.lock().ok()?.clone()
    }
}

impl EvaluationFormGateway for FakeEvaluationFormGateway {
    fn render(
        &self,
        details: &EvaluationFormDetails,
    ) -> Result<EvaluationFormDocument, EvaluationFormGatewayError> {
        if let Ok(mut rendered) = self.rendered.lock() {
            *rendered = Some(details.clone());
        }
        self.result.clone()
    }
}

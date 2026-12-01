use std::sync::{Arc, Mutex};

use lib_student::evaluation_form::{
    CalendarDate, Element, Evaluation, EvaluationFormDocument, EvaluationFormError,
    EvaluationFormRenderer, EvaluationFormRenderingError, FormDocument,
    GenerateEvaluationFormUseCase, TestType,
};
use lib_student::gateway_failure::FailureKind;
use lib_student::musician::{Instrument, MusicianLevel, StudentId};
use lib_student::roster::{Location, OrganistLevel, Student, StudentGatewayError, StudentPosition};
use pretty_assertions::assert_eq;

#[path = "support/helpers.rs"]
mod support;
use support::FakeStudentGateway;

const PDF_BYTES: [u8; 3] = [1, 2, 3];
// How far below its label, and to the right of the label's start, a written value may sit.
const VALUE_BELOW_LABEL: f32 = 20.0;
const VALUE_RIGHT_OF_LABEL: f32 = 30.0;

#[test]
fn a_student_missing_from_the_records_is_not_found() {
    let result = generate_for("unknown", Ok(vec![]), Ok(PDF_BYTES.to_vec()));

    assert_eq!(result, Err(EvaluationFormError::StudentNotFound));
}

#[test]
fn a_failure_to_retrieve_students_is_propagated() {
    let error = StudentGatewayError::UnableToPerformOperation {
        kind: FailureKind::Transient,
        details: "offline".to_owned(),
    };

    let result = generate_for("1", Err(error.clone()), Ok(PDF_BYTES.to_vec()));

    assert_eq!(result, Err(EvaluationFormError::Students(error)));
}

#[test]
fn a_failure_to_render_the_form_is_propagated() {
    let error = EvaluationFormRenderingError::UnableToRender {
        details: "unreadable font".to_owned(),
    };

    let result = generate_for("1", Ok(vec![organist("1")]), Err(error.clone()));

    assert_eq!(result, Err(EvaluationFormError::Rendering(error)));
}

#[test]
fn an_impossible_test_date_is_reported_instead_of_rendered() {
    let renderer = Arc::new(RecordingRenderer::default());

    let result = use_case(Ok(vec![organist("1")]), renderer.clone()).execute(
        &StudentId::new("1".to_owned()),
        CalendarDate {
            year: 2026,
            month: 2,
            day: 30,
        },
        a_test(),
    );

    assert_eq!(result, Err(EvaluationFormError::InvalidTestDate));
    assert_eq!(renderer.rendered(), None);
}

#[test]
fn the_rendered_form_is_named_after_the_candidate() {
    let result = generate_for("1", Ok(vec![organist("1")]), Ok(PDF_BYTES.to_vec()));

    assert_eq!(
        result,
        Ok(EvaluationFormDocument {
            file_name: "MARIA CONCEIÇÃO - FICHA DE AVALIAÇÃO.pdf".to_owned(),
            pdf_bytes: PDF_BYTES.to_vec(),
        })
    );
}

#[test]
fn characters_no_file_system_accepts_become_spaces_in_the_file_name() {
    let student = Student {
        name: "Ana/Lima".to_owned(),
        ..organist("1")
    };

    let file_name = generate_for("1", Ok(vec![student]), Ok(PDF_BYTES.to_vec()))
        .map(|document| document.file_name);

    assert_eq!(
        file_name,
        Ok("ANA LIMA - FICHA DE AVALIAÇÃO.pdf".to_owned())
    );
}

#[test]
fn the_candidate_and_their_location_are_written_in_capitals_under_their_labels() {
    let form = composed_for(organist("2"), a_test());

    assert_eq!(
        value_under(form.as_ref(), "Nome do Candidato"),
        Some("MARIA CONCEIÇÃO".to_owned())
    );
    assert_eq!(
        value_under(form.as_ref(), "Comum Congregação"),
        Some("JARDIM PALMARES".to_owned())
    );
    assert_eq!(
        value_under(form.as_ref(), "Municícpio"),
        Some("SÃO CARLOS".to_owned())
    );
}

#[test]
fn the_test_date_is_written_with_a_padded_day_and_month() {
    let form = composed_for(organist("1"), a_test());

    assert_eq!(
        value_under(form.as_ref(), "Data do Teste"),
        Some("07/03/2026".to_owned())
    );
}

#[test]
fn the_form_of_a_musician_names_their_instrument_in_portuguese() {
    let form = composed_for(musician_playing(Instrument::Trumpet), a_test());

    assert_eq!(
        value_under(form.as_ref(), "Instrumento"),
        Some("TROMPETE".to_owned())
    );
}

#[test]
fn an_msa_conclusion_leaves_out_the_instrument_of_a_musician() {
    let form = composed_for(
        musician_playing(Instrument::Trumpet),
        Evaluation::MsaConclusion,
    );

    assert_eq!(value_under(form.as_ref(), "Instrumento"), None);
}

#[test]
fn the_chosen_test_type_and_no_other_is_marked_with_an_x() {
    let rows = [
        (TestType::YouthService, "Reunião de Jovens e Menores"),
        (TestType::OfficialService, "Culto Oficial"),
        (TestType::Officialization, "Oficialização"),
        (TestType::Exchange, "Troca"),
        (TestType::Return, "Retorno"),
    ];

    for (chosen, _) in rows {
        let form = composed_for(organist("1"), a_full(chosen));
        let marked: Vec<&str> = rows
            .iter()
            .filter(|(_, row)| written_on_row(form.as_ref(), row).contains(&"X".to_owned()))
            .map(|(_, row)| *row)
            .collect();

        assert_eq!(
            marked,
            rows.iter()
                .filter(|(test_type, _)| *test_type == chosen)
                .map(|(_, row)| *row)
                .collect::<Vec<&str>>()
        );
    }
}

#[test]
fn a_practical_only_test_is_noted_on_its_row() {
    let practical_only = Evaluation::Test {
        test_type: TestType::Exchange,
        practical_only: true,
        method_name: "Galli".to_owned(),
    };

    let form = composed_for(organist("1"), practical_only);

    assert_eq!(
        written_on_row(form.as_ref(), "Troca"),
        vec!["X".to_owned(), "(Somente Prática Instrumental)".to_owned()]
    );
}

#[test]
fn a_full_test_carries_no_practical_only_note() {
    let form = composed_for(organist("1"), a_full(TestType::Exchange));

    assert_eq!(written_on_row(form.as_ref(), "Troca"), vec!["X".to_owned()]);
}

#[test]
fn an_msa_conclusion_is_written_on_the_officialization_row_and_marks_no_test_type() {
    let form = composed_for(organist("1"), Evaluation::MsaConclusion);
    let rows = [
        "Reunião de Jovens e Menores",
        "Culto Oficial",
        "Oficialização",
        "Troca",
        "Retorno",
    ];

    assert_eq!(
        rows.map(|row| written_on_row(form.as_ref(), row)),
        [
            vec![],
            vec![],
            vec!["CONCLUSÃO MSA".to_owned()],
            vec![],
            vec![]
        ]
    );
}

fn generate_for(
    id: &str,
    students: Result<Vec<Student>, StudentGatewayError>,
    rendering: Result<Vec<u8>, EvaluationFormRenderingError>,
) -> Result<EvaluationFormDocument, EvaluationFormError> {
    use_case(students, Arc::new(RecordingRenderer::returning(rendering))).execute(
        &StudentId::new(id.to_owned()),
        test_date(),
        a_test(),
    )
}

fn composed_for(student: Student, evaluation: Evaluation) -> Option<FormDocument> {
    let renderer = Arc::new(RecordingRenderer::default());
    let id = student.id.clone();

    let _ = use_case(Ok(vec![organist("other"), student]), renderer.clone()).execute(
        &id,
        test_date(),
        evaluation,
    );
    renderer.rendered()
}

fn use_case(
    students: Result<Vec<Student>, StudentGatewayError>,
    renderer: Arc<RecordingRenderer>,
) -> GenerateEvaluationFormUseCase {
    GenerateEvaluationFormUseCase::new(Arc::new(FakeStudentGateway::returning(students)), renderer)
}

/// The text written just below a label of the form, if any.
fn value_under(form: Option<&FormDocument>, label: &str) -> Option<String> {
    let texts = texts_of(form);
    let (_, label_x, label_baseline) = texts.iter().find(|(text, ..)| text == label)?;

    texts
        .iter()
        .find(|(_, x, baseline)| {
            (label_x - 1.0..label_x + VALUE_RIGHT_OF_LABEL).contains(x)
                && (label_baseline + 1.0..label_baseline + VALUE_BELOW_LABEL).contains(baseline)
        })
        .map(|(text, ..)| text.clone())
}

/// The texts written on the row of a test type, besides its label.
fn written_on_row(form: Option<&FormDocument>, row: &str) -> Vec<String> {
    let texts = texts_of(form);
    let Some((_, _, row_baseline)) = texts.iter().find(|(text, ..)| text.ends_with(row)) else {
        return Vec::new();
    };

    texts
        .iter()
        .filter(|(text, _, baseline)| (baseline - row_baseline).abs() < 1.0 && !text.ends_with(row))
        .map(|(text, ..)| text.clone())
        .collect()
}

fn texts_of(form: Option<&FormDocument>) -> Vec<(String, f32, f32)> {
    form.into_iter()
        .flat_map(|form| &form.pages)
        .flat_map(|page| &page.elements)
        .filter_map(|element| match element {
            Element::Text {
                text, x, baseline, ..
            } => Some((text.clone(), *x, *baseline)),
            _ => None,
        })
        .collect()
}

const fn test_date() -> CalendarDate {
    CalendarDate {
        year: 2026,
        month: 3,
        day: 7,
    }
}

fn a_test() -> Evaluation {
    Evaluation::Test {
        test_type: TestType::OfficialService,
        practical_only: true,
        method_name: "Galli".to_owned(),
    }
}

fn a_full(test_type: TestType) -> Evaluation {
    Evaluation::Test {
        test_type,
        practical_only: false,
        method_name: "Galli".to_owned(),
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

fn musician_playing(instrument: Instrument) -> Student {
    student(
        "1",
        StudentPosition::Musician {
            level: MusicianLevel::Candidate,
            instrument: Some(instrument),
        },
    )
}

fn student(id: &str, position: StudentPosition) -> Student {
    Student {
        id: StudentId::new(id.to_owned()),
        name: "Maria Conceição".to_owned(),
        position,
        location: Location {
            description: "Jardim Palmares | BR-SP-Araraquara-São Carlos".to_owned(),
            congregation: "Jardim Palmares".to_owned(),
            municipality: "São Carlos".to_owned(),
        },
    }
}

struct RecordingRenderer {
    result: Result<Vec<u8>, EvaluationFormRenderingError>,
    rendered: Mutex<Option<FormDocument>>,
}

impl Default for RecordingRenderer {
    fn default() -> Self {
        Self::returning(Ok(PDF_BYTES.to_vec()))
    }
}

impl RecordingRenderer {
    const fn returning(result: Result<Vec<u8>, EvaluationFormRenderingError>) -> Self {
        Self {
            result,
            rendered: Mutex::new(None),
        }
    }

    fn rendered(&self) -> Option<FormDocument> {
        self.rendered.lock().ok()?.clone()
    }
}

impl EvaluationFormRenderer for RecordingRenderer {
    fn render(&self, document: &FormDocument) -> Result<Vec<u8>, EvaluationFormRenderingError> {
        if let Ok(mut rendered) = self.rendered.lock() {
            *rendered = Some(document.clone());
        }
        self.result.clone()
    }
}

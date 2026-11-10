use chrono::NaiveDate;
use lopdf::{Document, Object, dictionary};
use pretty_assertions::assert_eq;
use student::adapters::gateways::EvaluationFormGatewayPdfImpl;
use student::application::gateways::{EvaluationFormGateway, EvaluationFormGatewayError};
use student::domain::entities::{Evaluation, EvaluationFormDetails, Instrument, TestType};

const REGULAR_FONT_SIZE: f32 = 10.0;
const PAGE_HEIGHT: f32 = 842.23;
const YOUTH_SERVICE_ROW: f32 = 74.4;
const OFFICIAL_SERVICE_ROW: f32 = 99.4;
const OFFICIALIZATION_ROW: f32 = 122.9;
const EXCHANGE_ROW: f32 = 148.2;
const RETURN_ROW: f32 = 171.4;
const METHOD_ROW_ON_SECOND_PAGE: f32 = 125.0;
const BASELINE_TOLERANCE: f32 = 0.1;

#[test]
fn a_corrupt_template_is_reported_as_a_render_failure() {
    let result = EvaluationFormGatewayPdfImpl::new(b"not a pdf").render(&details());

    assert!(matches!(
        result,
        Err(EvaluationFormGatewayError::UnableToRender { .. })
    ));
}

#[test]
fn the_bundled_template_renders_with_all_its_pages() {
    assert_eq!(
        rendered(&details()).map(|form| form.get_pages().len()),
        Some(2)
    );
}

#[test]
fn the_candidate_name_is_written_in_capitals_on_the_first_page() {
    assert!(first_page_text(&with_name("Ana Lima")).is_some_and(|text| text.contains("ANA LIMA")));
}

#[test]
fn the_location_is_written_on_the_first_page() {
    let text = first_page_text(&EvaluationFormDetails {
        congregation: "Vila Nery".to_owned(),
        municipality: "Ibate".to_owned(),
        ..details()
    });

    assert!(text.as_ref().is_some_and(|text| text.contains("VILA NERY")));
    assert!(text.is_some_and(|text| text.contains("IBATE")));
}

#[test]
fn an_unrecognised_instrument_is_written_as_reported() {
    let text = first_page_text(&with_instrument(Instrument::Unknown(
        "Bombardino".to_owned(),
    )));

    assert!(text.is_some_and(|text| text.contains("BOMBARDINO")));
}

#[test]
fn every_instrument_is_named_in_portuguese() {
    let names = [
        (Instrument::Violin, "VIOLINO"),
        (Instrument::Viola, "VIOLA"),
        (Instrument::Cello, "VIOLONCELO"),
        (Instrument::Flute, "FLAUTA"),
        (Instrument::Oboe, "OBO\u{c9}"),
        (Instrument::Bassoon, "FAGOTE"),
        (Instrument::Clarinet, "CLARINETE"),
        (Instrument::AltoClarinet, "CLARINETE ALTO"),
        (Instrument::BassClarinet, "CLARINETE BAIXO"),
        (Instrument::AltoSaxophone, "SAXOFONE ALTO"),
        (Instrument::CurvedSopranoSaxophone, "SAXOFONE SOPRANO CURVO"),
        (
            Instrument::StraightSopranoSaxophone,
            "SAXOFONE SOPRANO RETO",
        ),
        (Instrument::TenorSaxophone, "SAXOFONE TENOR"),
        (Instrument::Trumpet, "TROMPETE"),
        (Instrument::Cornet, "CORNET"),
        (Instrument::Flugelhorn, "FLUGELHORN"),
        (Instrument::FrenchHorn, "TROMPA"),
        (Instrument::Trombone, "TROMBONE"),
        (Instrument::Euphonium, "EUPHONIUM"),
        (Instrument::Tuba, "TUBA"),
        (Instrument::EnglishHorn, "CORNE INGL\u{ca}S"),
        (Instrument::ContraltoViolin, "VIOLINO CONTRALTO"),
    ];

    for (instrument, name) in names {
        let text = first_page_text(&with_instrument(instrument.clone()));

        assert!(
            text.is_some_and(|text| text.contains(name)),
            "{instrument:?} should be written as {name}"
        );
    }
}

#[test]
fn a_character_the_font_cannot_show_becomes_a_question_mark() {
    assert!(
        first_page_text(&with_name("Ana \u{4e2d} Lima"))
            .is_some_and(|text| text.contains("ANA ? LIMA"))
    );
}

#[test]
fn accented_capitals_survive() {
    assert!(
        first_page_text(&with_name("Conceição")).is_some_and(|text| text.contains("CONCEIÇÃO"))
    );
}

#[test]
fn a_short_text_uses_the_regular_font_size() {
    assert_eq!(
        font_size_of("ANA LIMA", &with_name("Ana Lima")),
        Some(REGULAR_FONT_SIZE)
    );
}

#[test]
fn a_text_too_long_for_its_box_is_written_smaller_and_whole() {
    let name = "Maria da Conceição Aparecida de Oliveira Santos Pereira Rodrigues Junior";

    assert!(
        font_size_of(&name.to_uppercase(), &with_name(name))
            .is_some_and(|size| size < REGULAR_FONT_SIZE)
    );
}

#[test]
fn the_suggested_file_name_is_the_capitalised_name_followed_by_the_form_title() {
    assert_eq!(
        file_name_for("Ana Lima"),
        Some("ANA LIMA - FICHA DE AVALIAÇÃO.pdf".to_owned())
    );
}

#[test]
fn characters_no_file_system_accepts_are_left_out_of_the_file_name() {
    assert_eq!(
        file_name_for(r#"A/B\C:D*E?F"G<H>I|J"#),
        Some("A B C D E F G H I J - FICHA DE AVALIAÇÃO.pdf".to_owned())
    );
}

#[test]
fn a_template_without_font_resources_is_reported_as_a_render_failure() {
    let template = template_without_font_resources().unwrap();

    let result = EvaluationFormGatewayPdfImpl::new(&template).render(&details());

    assert!(matches!(
        result,
        Err(EvaluationFormGatewayError::UnableToRender { .. })
    ));
}

#[test]
fn the_test_date_is_written_with_a_padded_day_and_month() {
    assert!(first_page_text(&details()).is_some_and(|text| text.contains("07/03/2026")));
}

#[test]
fn an_x_marks_the_row_of_the_chosen_test_type() {
    let rows = [
        (TestType::YouthService, YOUTH_SERVICE_ROW),
        (TestType::OfficialService, OFFICIAL_SERVICE_ROW),
        (TestType::Officialization, OFFICIALIZATION_ROW),
        (TestType::Exchange, EXCHANGE_ROW),
        (TestType::Return, RETURN_ROW),
    ];

    for (test_type, baseline_from_top) in rows {
        let drawn = drawn_on_form(&with_evaluation(a_test(test_type, false))).unwrap();

        let marks: Vec<&Drawn> = drawn.iter().filter(|text| text.text == b"X").collect();

        assert_eq!(marks.len(), 1, "{test_type:?} should be marked once");
        assert!(
            marks[0].is_on_row(baseline_from_top),
            "{test_type:?} marked at {}",
            marks[0].baseline_from_top
        );
        assert_eq!(marks[0].base_font, b"Helvetica");
    }
}

#[test]
fn a_practical_only_test_is_noted_in_regular_type_after_the_label() {
    let drawn = drawn_on_form(&with_evaluation(a_test(TestType::OfficialService, true))).unwrap();

    let note = drawn
        .iter()
        .find(|text| text.text == winansi("(Somente Prática Instrumental)"))
        .unwrap();

    assert_eq!(note.base_font, b"Helvetica");
    assert!(note.is_on_row(OFFICIAL_SERVICE_ROW));
}

#[test]
fn a_full_test_carries_no_practical_only_note() {
    let drawn = drawn_on_form(&details()).unwrap();

    assert!(!drawn.iter().any(|text| text.text.starts_with(b"(Somente")));
}

#[test]
fn an_msa_conclusion_is_written_in_bold_on_the_officialization_row_without_any_x() {
    let drawn = drawn_on_form(&with_evaluation(Evaluation::MsaConclusion)).unwrap();

    let conclusion = drawn
        .iter()
        .find(|text| text.text == winansi("CONCLUSÃO MSA"))
        .unwrap();

    assert_eq!(conclusion.base_font, b"Helvetica-Bold");
    assert!(conclusion.is_on_row(OFFICIALIZATION_ROW));
    assert!(!drawn.iter().any(|text| text.text == b"X"));
}

#[test]
fn the_method_is_written_in_capitals_on_its_row_of_the_second_page() {
    let drawn = drawn_on(
        &with_evaluation(Evaluation::Test {
            test_type: TestType::OfficialService,
            practical_only: false,
            method_name: "Almeida Dias".to_owned(),
        }),
        2,
    )
    .unwrap();

    let method = drawn
        .iter()
        .find(|text| text.text == b"ALMEIDA DIAS")
        .unwrap();

    assert_eq!(method.base_font, b"Helvetica");
    assert!(method.is_on_row(METHOD_ROW_ON_SECOND_PAGE));
}

#[test]
fn an_msa_conclusion_names_no_method() {
    let drawn = drawn_on(&with_evaluation(Evaluation::MsaConclusion), 2).unwrap();

    assert!(drawn.iter().all(|text| text.text.is_empty()));
}

#[test]
fn the_second_page_keeps_its_content_under_the_method() {
    assert!(
        rendered(&details())
            .and_then(|form| form.extract_text(&[2]).ok())
            .is_some_and(|text| text.contains("PRÁTICA INSTRUMENTAL"))
    );
}

fn details() -> EvaluationFormDetails {
    EvaluationFormDetails {
        candidate_name: "Maria Conceição".to_owned(),
        instrument: None,
        congregation: "Jardim Palmares".to_owned(),
        municipality: "São Carlos".to_owned(),
        test_date: NaiveDate::from_ymd_opt(2026, 3, 7).unwrap_or_default(),
        evaluation: a_test(TestType::OfficialService, false),
    }
}

fn a_test(test_type: TestType, practical_only: bool) -> Evaluation {
    Evaluation::Test {
        test_type,
        practical_only,
        method_name: "GALLI".to_owned(),
    }
}

fn rendered(details: &EvaluationFormDetails) -> Option<Document> {
    let document = EvaluationFormGatewayPdfImpl::bundled()
        .render(details)
        .ok()?;

    Document::load_mem(&document.pdf_bytes).ok()
}

fn first_page_text(details: &EvaluationFormDetails) -> Option<String> {
    rendered(details)?.extract_text(&[1]).ok()
}

fn with_name(candidate_name: &str) -> EvaluationFormDetails {
    EvaluationFormDetails {
        candidate_name: candidate_name.to_owned(),
        ..details()
    }
}

fn with_instrument(instrument: Instrument) -> EvaluationFormDetails {
    EvaluationFormDetails {
        instrument: Some(instrument),
        ..details()
    }
}

fn font_size_of(text: &str, details: &EvaluationFormDetails) -> Option<f32> {
    drawn_on_form(details)?
        .into_iter()
        .find(|drawn| drawn.text == winansi(text))
        .map(|drawn| drawn.size)
}

fn file_name_for(candidate_name: &str) -> Option<String> {
    EvaluationFormGatewayPdfImpl::bundled()
        .render(&with_name(candidate_name))
        .ok()
        .map(|document| document.file_name)
}

fn with_evaluation(evaluation: Evaluation) -> EvaluationFormDetails {
    EvaluationFormDetails {
        evaluation,
        ..details()
    }
}

fn drawn_on_form(details: &EvaluationFormDetails) -> Option<Vec<Drawn>> {
    drawn_on(details, 1)
}

fn drawn_on(details: &EvaluationFormDetails, page: u32) -> Option<Vec<Drawn>> {
    let form = rendered(details)?;
    let page = *form.get_pages().get(&page)?;
    let fonts = form.get_page_fonts(page).ok()?;
    let content = form.get_and_decode_page_content(page).ok()?;
    let mut base_font: Vec<u8> = Vec::new();
    let mut size: f32 = 0.0;
    let mut baseline_from_top: f32 = 0.0;
    let mut drawn: Vec<Drawn> = Vec::new();

    for operation in content.operations {
        match (operation.operator.as_str(), operation.operands.as_slice()) {
            ("Tf", [Object::Name(name), font_size]) => {
                size = font_size.as_float().ok()?;
                base_font = fonts
                    .get(name)?
                    .get(b"BaseFont")
                    .ok()?
                    .as_name()
                    .ok()?
                    .to_vec();
            }
            ("Td", [_, y]) => baseline_from_top = PAGE_HEIGHT - y.as_float().ok()?,
            ("Tj", [Object::String(text, _)]) if base_font.starts_with(b"Helvetica") => {
                drawn.push(Drawn {
                    text: text.clone(),
                    base_font: base_font.clone(),
                    size,
                    baseline_from_top,
                });
            }
            _ => {}
        }
    }
    Some(drawn)
}

struct Drawn {
    text: Vec<u8>,
    base_font: Vec<u8>,
    size: f32,
    baseline_from_top: f32,
}

impl Drawn {
    fn is_on_row(&self, baseline_from_top: f32) -> bool {
        (self.baseline_from_top - baseline_from_top).abs() < BASELINE_TOLERANCE
    }
}

fn winansi(text: &str) -> Vec<u8> {
    text.chars()
        .filter_map(|character| u8::try_from(character).ok())
        .collect()
}

fn template_without_font_resources() -> Option<Vec<u8>> {
    let mut template = Document::with_version("1.5");
    let pages = template.new_object_id();
    let page = template.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages,
        "Resources" => dictionary! {},
    });
    template.objects.insert(
        pages,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => vec![Object::Reference(page)],
            "Count" => 1,
        }),
    );
    let catalog = template.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages,
    });
    template.trailer.set("Root", catalog);

    let mut bytes = Vec::new();
    template.save_to(&mut bytes).ok()?;
    Some(bytes)
}

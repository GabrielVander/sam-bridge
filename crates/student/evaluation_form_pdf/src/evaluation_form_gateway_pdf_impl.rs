use std::iter::once;

use lopdf::content::{Content, Operation};
use lopdf::{Dictionary, Document, Object, ObjectId, Stream, StringFormat, dictionary};
use student::application::gateways::{EvaluationFormGateway, EvaluationFormGatewayError};
use student::domain::entities::{
    Evaluation, EvaluationFormDetails, EvaluationFormDocument, Instrument, TestType,
};

const BUNDLED_TEMPLATE: &[u8] = include_bytes!("../assets/ficha_de_avaliacao.pdf");

const FORM_TITLE: &str = "FICHA DE AVALIAÇÃO";
const CHARACTERS_ILLEGAL_IN_FILE_NAMES: [char; 9] = ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];
const FORM_PAGE: u32 = 1;
const PRACTICAL_TEST_PAGE: u32 = 2;
const FONT_RESOURCE_NAME: &str = "EvaluationFormFont";
const BOLD_FONT_RESOURCE_NAME: &str = "EvaluationFormBoldFont";
const REGULAR_FONT_SIZE: f32 = 10.0;
const AVERAGE_CAPITAL_WIDTH_IN_EMS: f32 = 0.7;
const PAGE_HEIGHT: f32 = 842.23;
const CANDIDATE_NAME: Field = Field {
    x: 17.0,
    baseline_from_top: 217.0,
    max_width: 265.0,
};
const INSTRUMENT: Field = Field {
    x: 287.0,
    baseline_from_top: 217.0,
    max_width: 190.0,
};
const CONGREGATION: Field = Field {
    x: 17.0,
    baseline_from_top: 245.0,
    max_width: 154.0,
};
const MUNICIPALITY: Field = Field {
    x: 176.0,
    baseline_from_top: 245.0,
    max_width: 146.0,
};
const TEST_DATE: Field = Field {
    x: 505.0,
    baseline_from_top: 217.0,
    max_width: 70.0,
};
const METHOD_NAME: Field = Field {
    x: 136.8,
    baseline_from_top: 125.0,
    max_width: 92.0,
};
const TEST_DATE_FORMAT: &str = "%d/%m/%Y";
const OFFICIALIZATION_ROW_BASELINE: f32 = 122.9;
const PRACTICAL_ONLY_NOTE: &str = "(Somente Prática Instrumental)";
const PRACTICAL_ONLY_GAP: f32 = 4.0;
// Any larger and the note crosses the frame on the longest row, Reunião de Jovens e Menores.
const PRACTICAL_ONLY_FONT_SIZE: f32 = 13.0;
const MSA_CONCLUSION: &str = "CONCLUSÃO MSA";
const MSA_CONCLUSION_X: f32 = 379.5;
const MSA_CONCLUSION_FONT_SIZE: f32 = 14.0;
const TEST_TYPE_MARK_X: f32 = 169.0;
// The gap between the template's parentheses only fits an X this small.
const TEST_TYPE_MARK_FONT_SIZE: f32 = 11.0;

pub struct EvaluationFormGatewayPdfImpl {
    template: Vec<u8>,
}

impl EvaluationFormGatewayPdfImpl {
    #[must_use]
    pub fn bundled() -> Self {
        Self::new(BUNDLED_TEMPLATE)
    }

    #[must_use]
    pub fn new(template: &[u8]) -> Self {
        Self {
            template: template.to_vec(),
        }
    }
}

impl EvaluationFormGateway for EvaluationFormGatewayPdfImpl {
    fn render(
        &self,
        details: &EvaluationFormDetails,
    ) -> Result<EvaluationFormDocument, EvaluationFormGatewayError> {
        let pdf_bytes: Vec<u8> = self.fill_template(details).map_err(|error| {
            EvaluationFormGatewayError::UnableToRender {
                details: error.to_string(),
            }
        })?;

        Ok(EvaluationFormDocument {
            file_name: file_name_for(&details.candidate_name),
            pdf_bytes,
        })
    }
}

impl EvaluationFormGatewayPdfImpl {
    fn fill_template(&self, details: &EvaluationFormDetails) -> Result<Vec<u8>, lopdf::Error> {
        let mut document: Document = Document::load_mem(&self.template)?;
        overlay_page(&mut document, FORM_PAGE, &overlay(details))?;
        overlay_page(
            &mut document,
            PRACTICAL_TEST_PAGE,
            &practical_test_overlay(&details.evaluation),
        )?;

        let mut pdf_bytes: Vec<u8> = Vec::new();
        document.save_to(&mut pdf_bytes)?;
        Ok(pdf_bytes)
    }
}

fn overlay_page(
    document: &mut Document,
    page_number: u32,
    content: &Content<Vec<Operation>>,
) -> Result<(), lopdf::Error> {
    let page: ObjectId = *document
        .get_pages()
        .get(&page_number)
        .ok_or(lopdf::Error::PageNumberNotFound(page_number))?;

    add_fonts(document, page)?;
    isolate_existing_content(document, page)?;
    document.add_page_contents(page, content.encode()?)
}

fn file_name_for(candidate_name: &str) -> String {
    let name: String = candidate_name
        .to_uppercase()
        .replace(CHARACTERS_ILLEGAL_IN_FILE_NAMES, " ");

    format!("{name} - {FORM_TITLE}.pdf")
}

fn add_fonts(document: &mut Document, page: ObjectId) -> Result<(), lopdf::Error> {
    let regular: ObjectId = add_font(document, "Helvetica");
    let bold: ObjectId = add_font(document, "Helvetica-Bold");
    let resources: &Dictionary = document.get_or_create_resources(page)?.as_dict()?;
    let fonts: ObjectId = resources.get(b"Font")?.as_reference()?;
    let fonts: &mut Dictionary = document.get_dictionary_mut(fonts)?;

    fonts.set(FONT_RESOURCE_NAME, regular);
    fonts.set(BOLD_FONT_RESOURCE_NAME, bold);
    Ok(())
}

fn add_font(document: &mut Document, base_font: &str) -> ObjectId {
    document.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => base_font,
        "Encoding" => "WinAnsiEncoding",
    })
}

// The template may leave a transformed graphics state behind, which would displace the overlay.
fn isolate_existing_content(document: &mut Document, page: ObjectId) -> Result<(), lopdf::Error> {
    let existing: Vec<ObjectId> = document.get_page_contents(page);
    let save_state: ObjectId = add_content_stream(document, b"q");
    let restore_state: ObjectId = add_content_stream(document, b"Q");
    let contents: Vec<Object> = once(save_state)
        .chain(existing)
        .chain(once(restore_state))
        .map(Object::Reference)
        .collect();

    document.get_dictionary_mut(page)?.set("Contents", contents);
    Ok(())
}

fn add_content_stream(document: &mut Document, content: &[u8]) -> ObjectId {
    document.add_object(Stream::new(Dictionary::new(), content.to_vec()))
}

fn overlay(details: &EvaluationFormDetails) -> Content<Vec<Operation>> {
    let instrument: &str = details.instrument.as_ref().map_or("", instrument_name);
    let test_date: String = details.test_date.format(TEST_DATE_FORMAT).to_string();
    let fields: [(&Field, &str); 5] = [
        (&CANDIDATE_NAME, &details.candidate_name),
        (&INSTRUMENT, instrument),
        (&CONGREGATION, &details.congregation),
        (&MUNICIPALITY, &details.municipality),
        (&TEST_DATE, &test_date),
    ];

    Content {
        operations: fields
            .into_iter()
            .flat_map(|(field, text)| draw(field, text))
            .chain(evaluation_marks(&details.evaluation))
            .collect(),
    }
}

fn practical_test_overlay(evaluation: &Evaluation) -> Content<Vec<Operation>> {
    let method_name: &str = match evaluation {
        Evaluation::Test { method_name, .. } => method_name,
        Evaluation::MsaConclusion => "",
    };

    Content {
        operations: draw(&METHOD_NAME, method_name).to_vec(),
    }
}

fn evaluation_marks(evaluation: &Evaluation) -> Vec<Operation> {
    match evaluation {
        Evaluation::Test {
            test_type,
            practical_only,
            ..
        } => {
            let row: TestTypeRow = row_of(*test_type);
            let mark: [Operation; 5] = draw_text(
                FONT_RESOURCE_NAME,
                TEST_TYPE_MARK_FONT_SIZE,
                TEST_TYPE_MARK_X,
                row.baseline_from_top,
                b"X".to_vec(),
            );
            let note: Option<[Operation; 5]> = practical_only.then(|| {
                draw_text(
                    FONT_RESOURCE_NAME,
                    PRACTICAL_ONLY_FONT_SIZE,
                    row.label_end + PRACTICAL_ONLY_GAP,
                    row.baseline_from_top,
                    winansi(PRACTICAL_ONLY_NOTE),
                )
            });

            mark.into_iter().chain(note.into_iter().flatten()).collect()
        }
        Evaluation::MsaConclusion => draw_text(
            BOLD_FONT_RESOURCE_NAME,
            MSA_CONCLUSION_FONT_SIZE,
            MSA_CONCLUSION_X,
            OFFICIALIZATION_ROW_BASELINE,
            winansi(MSA_CONCLUSION),
        )
        .to_vec(),
    }
}

const fn row_of(test_type: TestType) -> TestTypeRow {
    match test_type {
        TestType::YouthService => TestTypeRow {
            baseline_from_top: 74.4,
            label_end: 385.9,
        },
        TestType::OfficialService => TestTypeRow {
            baseline_from_top: 99.4,
            label_end: 267.3,
        },
        TestType::Officialization => TestTypeRow {
            baseline_from_top: OFFICIALIZATION_ROW_BASELINE,
            label_end: 270.5,
        },
        TestType::Exchange => TestTypeRow {
            baseline_from_top: 148.2,
            label_end: 223.0,
        },
        TestType::Return => TestTypeRow {
            baseline_from_top: 171.4,
            label_end: 238.5,
        },
    }
}

fn instrument_name(instrument: &Instrument) -> &str {
    match instrument {
        Instrument::Violin => "VIOLINO",
        Instrument::Viola => "VIOLA",
        Instrument::Cello => "VIOLONCELO",
        Instrument::Flute => "FLAUTA",
        Instrument::Oboe => "OBOÉ",
        Instrument::Bassoon => "FAGOTE",
        Instrument::Clarinet => "CLARINETE",
        Instrument::AltoClarinet => "CLARINETE ALTO",
        Instrument::BassClarinet => "CLARINETE BAIXO",
        Instrument::AltoSaxophone => "SAXOFONE ALTO",
        Instrument::CurvedSopranoSaxophone => "SAXOFONE SOPRANO CURVO",
        Instrument::StraightSopranoSaxophone => "SAXOFONE SOPRANO RETO",
        Instrument::TenorSaxophone => "SAXOFONE TENOR",
        Instrument::Trumpet => "TROMPETE",
        Instrument::Cornet => "CORNET",
        Instrument::Flugelhorn => "FLUGELHORN",
        Instrument::FrenchHorn => "TROMPA",
        Instrument::Trombone => "TROMBONE",
        Instrument::Euphonium => "EUPHONIUM",
        Instrument::Tuba => "TUBA",
        Instrument::EnglishHorn => "CORNE INGLÊS",
        Instrument::ContraltoViolin => "VIOLINO CONTRALTO",
        Instrument::Unknown(raw) => raw,
    }
}

fn draw(field: &Field, text: &str) -> [Operation; 5] {
    let text: Vec<u8> = winansi(&text.to_uppercase());

    draw_text(
        FONT_RESOURCE_NAME,
        font_size_fitting(field.max_width, &text),
        field.x,
        field.baseline_from_top,
        text,
    )
}

fn draw_text(
    font: &str,
    size: f32,
    x: f32,
    baseline_from_top: f32,
    text: Vec<u8>,
) -> [Operation; 5] {
    [
        Operation::new("BT", vec![]),
        Operation::new(
            "Tf",
            vec![Object::Name(font.as_bytes().to_vec()), size.into()],
        ),
        Operation::new(
            "Td",
            vec![x.into(), (PAGE_HEIGHT - baseline_from_top).into()],
        ),
        Operation::new("Tj", vec![Object::String(text, StringFormat::Literal)]),
        Operation::new("ET", vec![]),
    ]
}

fn font_size_fitting(max_width: f32, text: &[u8]) -> f32 {
    let characters: f32 = f32::from(u16::try_from(text.len()).unwrap_or(u16::MAX));

    (max_width / (characters * AVERAGE_CAPITAL_WIDTH_IN_EMS)).min(REGULAR_FONT_SIZE)
}

fn winansi(text: &str) -> Vec<u8> {
    text.chars()
        .map(|character| u8::try_from(character).unwrap_or(b'?'))
        .collect()
}

struct TestTypeRow {
    baseline_from_top: f32,
    label_end: f32,
}

struct Field {
    x: f32,
    baseline_from_top: f32,
    max_width: f32,
}

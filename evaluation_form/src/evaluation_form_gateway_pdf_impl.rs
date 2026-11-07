use std::iter::once;

use lopdf::content::{Content, Operation};
use lopdf::{Dictionary, Document, Object, ObjectId, Stream, StringFormat, dictionary};
use student::application::gateways::{EvaluationFormGateway, EvaluationFormGatewayError};
use student::domain::entities::{EvaluationFormDetails, EvaluationFormDocument, Instrument};

const BUNDLED_TEMPLATE: &[u8] = include_bytes!("../assets/ficha_de_avaliacao.pdf");

const FORM_TITLE: &str = "FICHA DE AVALIAÇÃO";
const CHARACTERS_ILLEGAL_IN_FILE_NAMES: [char; 9] = ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];
const FORM_PAGE: u32 = 1;
const FONT_RESOURCE_NAME: &str = "EvaluationFormFont";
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
        let form_page: ObjectId = *document
            .get_pages()
            .get(&FORM_PAGE)
            .ok_or(lopdf::Error::PageNumberNotFound(FORM_PAGE))?;

        add_font(&mut document, form_page)?;
        isolate_existing_content(&mut document, form_page)?;
        document.add_page_contents(form_page, overlay(details).encode()?)?;

        let mut pdf_bytes: Vec<u8> = Vec::new();
        document.save_to(&mut pdf_bytes)?;
        Ok(pdf_bytes)
    }
}

fn file_name_for(candidate_name: &str) -> String {
    let name: String = candidate_name
        .to_uppercase()
        .replace(CHARACTERS_ILLEGAL_IN_FILE_NAMES, " ");

    format!("{name} - {FORM_TITLE}.pdf")
}

fn add_font(document: &mut Document, page: ObjectId) -> Result<(), lopdf::Error> {
    let font: ObjectId = document.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
        "Encoding" => "WinAnsiEncoding",
    });
    let fonts: ObjectId = document
        .get_or_create_resources(page)?
        .as_dict()?
        .get(b"Font")?
        .as_reference()?;

    document
        .get_object_mut(fonts)?
        .as_dict_mut()?
        .set(FONT_RESOURCE_NAME, font);
    Ok(())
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

    document
        .get_object_mut(page)?
        .as_dict_mut()?
        .set("Contents", contents);
    Ok(())
}

fn add_content_stream(document: &mut Document, content: &[u8]) -> ObjectId {
    document.add_object(Stream::new(Dictionary::new(), content.to_vec()))
}

fn overlay(details: &EvaluationFormDetails) -> Content<Vec<Operation>> {
    let instrument: &str = details.instrument.as_ref().map_or("", instrument_name);
    let fields: [(&Field, &str); 4] = [
        (&CANDIDATE_NAME, &details.candidate_name),
        (&INSTRUMENT, instrument),
        (&CONGREGATION, &details.congregation),
        (&MUNICIPALITY, &details.municipality),
    ];

    Content {
        operations: fields
            .into_iter()
            .flat_map(|(field, text)| draw(field, text))
            .collect(),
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
    let text: Vec<u8> = winansi_uppercase(text);

    [
        Operation::new("BT", vec![]),
        Operation::new(
            "Tf",
            vec![
                Object::Name(FONT_RESOURCE_NAME.as_bytes().to_vec()),
                font_size_fitting(field.max_width, &text).into(),
            ],
        ),
        Operation::new(
            "Td",
            vec![
                field.x.into(),
                (PAGE_HEIGHT - field.baseline_from_top).into(),
            ],
        ),
        Operation::new("Tj", vec![Object::String(text, StringFormat::Literal)]),
        Operation::new("ET", vec![]),
    ]
}

fn font_size_fitting(max_width: f32, text: &[u8]) -> f32 {
    let characters: f32 = f32::from(u16::try_from(text.len()).unwrap_or(u16::MAX));

    (max_width / (characters * AVERAGE_CAPITAL_WIDTH_IN_EMS)).min(REGULAR_FONT_SIZE)
}

fn winansi_uppercase(text: &str) -> Vec<u8> {
    text.to_uppercase()
        .chars()
        .map(|character| u8::try_from(character).unwrap_or(b'?'))
        .collect()
}

struct Field {
    x: f32,
    baseline_from_top: f32,
    max_width: f32,
}

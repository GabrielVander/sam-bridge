use lopdf::content::Operation;
use lopdf::{Object, StringFormat};

pub const FONT_RESOURCE_NAME: &str = "EvaluationFormFont";
pub const BOLD_FONT_RESOURCE_NAME: &str = "EvaluationFormBoldFont";
const REGULAR_FONT_SIZE: f32 = 10.0;
const AVERAGE_CAPITAL_WIDTH_IN_EMS: f32 = 0.7;
const PAGE_HEIGHT: f32 = 842.23;

pub fn draw(field: &Field, text: &str) -> [Operation; 5] {
    let text: Vec<u8> = winansi(&text.to_uppercase());

    draw_text(
        &TextPlacement {
            font: FONT_RESOURCE_NAME,
            size: font_size_fitting(field.max_width, &text),
            x: field.x,
            baseline_from_top: field.baseline_from_top,
        },
        text,
    )
}

pub fn draw_text(placement: &TextPlacement, text: Vec<u8>) -> [Operation; 5] {
    [
        Operation::new("BT", vec![]),
        Operation::new(
            "Tf",
            vec![
                Object::Name(placement.font.as_bytes().to_vec()),
                placement.size.into(),
            ],
        ),
        Operation::new(
            "Td",
            vec![
                placement.x.into(),
                (PAGE_HEIGHT - placement.baseline_from_top).into(),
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

pub fn winansi(text: &str) -> Vec<u8> {
    text.chars()
        .map(|character| u8::try_from(character).unwrap_or(b'?'))
        .collect()
}

pub struct Field {
    pub x: f32,
    pub baseline_from_top: f32,
    pub max_width: f32,
}

pub struct TextPlacement<'a> {
    pub font: &'a str,
    pub size: f32,
    pub x: f32,
    pub baseline_from_top: f32,
}

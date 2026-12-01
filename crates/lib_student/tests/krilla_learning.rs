use krilla::Document;
use krilla::geom::Point;
use krilla::page::PageSettings;
use krilla::text::{Font, TextDirection};
use pretty_assertions::assert_eq;

const A4_WIDTH: f32 = 595.28;
const A4_HEIGHT: f32 = 841.89;
const LIBERATION_SANS: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/assets/fonts/LiberationSans-Regular.ttf"
));

#[test]
fn a_page_keeps_its_size_and_its_text_can_be_extracted() {
    let pdf = lopdf::Document::load_mem(&pdf_with_text("Nome do Candidato").unwrap()).unwrap();
    let page = *pdf.get_pages().get(&1).unwrap();
    let media_box = pdf
        .get_dictionary(page)
        .unwrap()
        .get(b"MediaBox")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|side| side.as_float().unwrap())
        .collect::<Vec<f32>>();

    assert_eq!(media_box, vec![0.0, 0.0, A4_WIDTH, A4_HEIGHT]);
    assert!(
        pdf.extract_text(&[1])
            .unwrap()
            .contains("Nome do Candidato")
    );
}

#[test]
fn an_embedded_font_is_recorded_under_its_own_name() {
    let pdf = lopdf::Document::load_mem(&pdf_with_text("Instrumento").unwrap()).unwrap();
    let page = *pdf.get_pages().get(&1).unwrap();
    let base_fonts = pdf
        .get_page_fonts(page)
        .unwrap()
        .values()
        .map(|font| {
            String::from_utf8_lossy(font.get(b"BaseFont").unwrap().as_name().unwrap()).into_owned()
        })
        .collect::<Vec<String>>();

    assert!(
        base_fonts
            .iter()
            .any(|name| name.ends_with("+LiberationSans")),
        "{base_fonts:?}"
    );
}

#[test]
fn bytes_that_are_not_a_font_are_rejected() {
    assert!(Font::new(b"not a font".to_vec().into(), 0).is_none());
}

fn pdf_with_text(text: &str) -> Option<Vec<u8>> {
    let font = Font::new(LIBERATION_SANS.to_vec().into(), 0)?;
    let mut document = Document::new();
    let mut page = document.start_page_with(PageSettings::from_wh(A4_WIDTH, A4_HEIGHT)?);
    let mut surface = page.surface();

    surface.draw_text(
        Point::from_xy(20.0, 40.0),
        font,
        10.0,
        text,
        false,
        TextDirection::Auto,
    );
    surface.finish();
    page.finish();
    document.finish().ok()
}

use krilla::Document;
use krilla::geom::Point;
use krilla::page::PageSettings;
use krilla::surface::Surface;
use krilla::text::{Font, TextDirection};

use crate::evaluation_form::{
    Element, EvaluationFormRenderer, EvaluationFormRenderingError, FormDocument, FormPage, Typeface,
};

macro_rules! font_file {
    ($name:literal) => {
        include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/fonts/", $name))
    };
}

const LIBERATION_SANS: &[u8] = font_file!("LiberationSans-Regular.ttf");
const LIBERATION_SANS_BOLD: &[u8] = font_file!("LiberationSans-Bold.ttf");
const CARLITO: &[u8] = font_file!("Carlito-Regular.ttf");
const CARLITO_BOLD: &[u8] = font_file!("Carlito-Bold.ttf");
const LIBERATION_SERIF: &[u8] = font_file!("LiberationSerif-Regular.ttf");
const LIBERATION_SERIF_BOLD: &[u8] = font_file!("LiberationSerif-Bold.ttf");

pub struct EvaluationFormRendererKrillaImpl;

impl EvaluationFormRendererKrillaImpl {
    #[must_use]
    pub const fn bundled() -> Self {
        Self
    }
}

impl EvaluationFormRenderer for EvaluationFormRendererKrillaImpl {
    fn render(&self, document: &FormDocument) -> Result<Vec<u8>, EvaluationFormRenderingError> {
        let mut pdf: Document = Document::new();

        for page in &document.pages {
            draw_page(&mut pdf, page)?;
        }
        pdf.finish()
            .map_err(|error| unable_to_render(format!("{error:?}")))
    }
}

fn draw_page(pdf: &mut Document, page: &FormPage) -> Result<(), EvaluationFormRenderingError> {
    let settings: PageSettings =
        PageSettings::from_wh(page.width, page.height).ok_or_else(|| {
            unable_to_render(format!(
                "a page of {} by {} points has no area",
                page.width, page.height
            ))
        })?;
    let mut pdf_page = pdf.start_page_with(settings);
    let mut surface: Surface = pdf_page.surface();

    for element in &page.elements {
        draw(&mut surface, element)?;
    }
    surface.finish();
    pdf_page.finish();
    Ok(())
}

fn draw(surface: &mut Surface, element: &Element) -> Result<(), EvaluationFormRenderingError> {
    match element {
        Element::Text {
            text,
            typeface,
            size,
            x,
            baseline,
        } => surface.draw_text(
            Point::from_xy(*x, *baseline),
            font_for(*typeface)?,
            *size,
            text,
            false,
            TextDirection::Auto,
        ),
    }
    Ok(())
}

fn font_for(typeface: Typeface) -> Result<Font, EvaluationFormRenderingError> {
    // Each clone has the same character widths as the face it stands in for.
    let file: &'static [u8] = match typeface {
        Typeface::Arial => LIBERATION_SANS,
        Typeface::ArialBold | Typeface::LiberationSansBold => LIBERATION_SANS_BOLD,
        Typeface::Calibri => CARLITO,
        Typeface::CalibriBold => CARLITO_BOLD,
        Typeface::TimesNewRoman => LIBERATION_SERIF,
        Typeface::TimesNewRomanBold => LIBERATION_SERIF_BOLD,
    };

    Font::new(file.to_vec().into(), 0)
        .ok_or_else(|| unable_to_render(format!("the font for {typeface:?} cannot be read")))
}

const fn unable_to_render(details: String) -> EvaluationFormRenderingError {
    EvaluationFormRenderingError::UnableToRender { details }
}

mod typefaces;

use krilla::Document;
use krilla::geom::Point;
use krilla::page::PageSettings;
use krilla::surface::Surface;
use krilla::text::TextDirection;
use typefaces::{LoadedTypeface, Typefaces};

use crate::evaluation_form::{
    Element, EvaluationFormRenderer, EvaluationFormRenderingError, FormDocument, FormPage,
};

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
        let mut typefaces: Typefaces = Typefaces::default();

        for page in &document.pages {
            draw_page(&mut pdf, page, &mut typefaces)?;
        }
        pdf.finish()
            .map_err(|error| unable_to_render(format!("{error:?}")))
    }
}

fn draw_page(
    pdf: &mut Document,
    page: &FormPage,
    typefaces: &mut Typefaces,
) -> Result<(), EvaluationFormRenderingError> {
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
        draw(&mut surface, element, typefaces)?;
    }
    surface.finish();
    pdf_page.finish();
    Ok(())
}

fn draw(
    surface: &mut Surface,
    element: &Element,
    typefaces: &mut Typefaces,
) -> Result<(), EvaluationFormRenderingError> {
    match element {
        Element::Text {
            text,
            typeface,
            size,
            x,
            baseline,
            fit_width,
        } => {
            let typeface: &LoadedTypeface = typefaces.get(*typeface)?;
            let size: f32 =
                fit_width.map_or(*size, |width| typeface.size_fitting(text, *size, width));

            surface.draw_text(
                Point::from_xy(*x, *baseline),
                typeface.font.clone(),
                size,
                text,
                false,
                TextDirection::Auto,
            );
        }
    }
    Ok(())
}

const fn unable_to_render(details: String) -> EvaluationFormRenderingError {
    EvaluationFormRenderingError::UnableToRender { details }
}

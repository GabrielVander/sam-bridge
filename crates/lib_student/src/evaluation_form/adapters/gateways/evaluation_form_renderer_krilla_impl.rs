use krilla::Document;
use krilla::page::PageSettings;

use crate::evaluation_form::{
    EvaluationFormRenderer, EvaluationFormRenderingError, FormDocument, FormPage,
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

    pdf.start_page_with(settings).finish();
    Ok(())
}

const fn unable_to_render(details: String) -> EvaluationFormRenderingError {
    EvaluationFormRenderingError::UnableToRender { details }
}

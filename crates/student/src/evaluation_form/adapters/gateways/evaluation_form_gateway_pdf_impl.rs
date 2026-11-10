mod form_layout;
mod page_overlay;
mod text_drawing;

use crate::application::gateways::{EvaluationFormGateway, EvaluationFormGatewayError};
use crate::domain::entities::{EvaluationFormDetails, EvaluationFormDocument};
use lopdf::Document;

use form_layout::{form_page_overlay, practical_test_page_overlay};
use page_overlay::overlay_page;

const BUNDLED_TEMPLATE: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/assets/ficha_de_avaliacao.pdf"
));

const FORM_TITLE: &str = "FICHA DE AVALIAÇÃO";
const CHARACTERS_ILLEGAL_IN_FILE_NAMES: [char; 9] = ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];
const FORM_PAGE: u32 = 1;
const PRACTICAL_TEST_PAGE: u32 = 2;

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
        overlay_page(&mut document, FORM_PAGE, &form_page_overlay(details))?;
        overlay_page(
            &mut document,
            PRACTICAL_TEST_PAGE,
            &practical_test_page_overlay(&details.evaluation),
        )?;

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

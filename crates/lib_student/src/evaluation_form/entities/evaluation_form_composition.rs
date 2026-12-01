mod first_page;
mod form_elements;
mod instrument_names;
mod second_page;

use crate::evaluation_form::{EvaluationFormDetails, FormDocument};

const FORM_TITLE: &str = "FICHA DE AVALIAÇÃO";
const CHARACTERS_ILLEGAL_IN_FILE_NAMES: [char; 9] = ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];

/// Lays out the evaluation form, as the CCB prints it, filled in with the details.
pub fn compose(details: &EvaluationFormDetails) -> FormDocument {
    FormDocument {
        pages: vec![first_page::compose(details), second_page::compose()],
    }
}

pub fn file_name_for(candidate_name: &str) -> String {
    let name: String = candidate_name
        .to_uppercase()
        .replace(CHARACTERS_ILLEGAL_IN_FILE_NAMES, " ");

    format!("{name} - {FORM_TITLE}.pdf")
}

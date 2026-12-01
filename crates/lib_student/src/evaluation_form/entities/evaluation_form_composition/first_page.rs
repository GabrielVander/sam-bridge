use super::form_elements::{filled_in, page, text};
use super::instrument_names::instrument_name;
use crate::evaluation_form::{Element, EvaluationFormDetails, FormPage, Typeface};

const LABEL_SIZE: f32 = 9.01;
const VALUE_SIZE: f32 = 10.0;
const TEST_DATE_FORMAT: &str = "%d/%m/%Y";

pub fn compose(details: &EvaluationFormDetails) -> FormPage {
    page(identification(details))
}

fn identification(details: &EvaluationFormDetails) -> Vec<Element> {
    let instrument: &str = details.instrument.as_ref().map_or("", instrument_name);
    let test_date: String = details.test_date.format(TEST_DATE_FORMAT).to_string();

    vec![
        label((17.18, 202.71), "Nome do Candidato"),
        label((287.09, 202.71), "Instrumento"),
        label((483.22, 202.71), "Data do Teste"),
        label((17.18, 230.68), "Comum Congregação"),
        label((176.06, 230.68), "Municícpio"),
        label((326.61, 230.46), "Encarregado"),
        filled_in(VALUE_SIZE, (17.0, 217.0), 265.0, &details.candidate_name),
        filled_in(VALUE_SIZE, (287.0, 217.0), 190.0, instrument),
        filled_in(VALUE_SIZE, (505.0, 217.0), 70.0, &test_date),
        filled_in(VALUE_SIZE, (17.0, 245.0), 154.0, &details.congregation),
        filled_in(VALUE_SIZE, (176.0, 245.0), 146.0, &details.municipality),
    ]
    .into_iter()
    .filter(|element| !matches!(element, Element::Text { text, .. } if text.is_empty()))
    .collect()
}

fn label(position: (f32, f32), name: &str) -> Element {
    text(Typeface::ArialBold, LABEL_SIZE, position, name)
}

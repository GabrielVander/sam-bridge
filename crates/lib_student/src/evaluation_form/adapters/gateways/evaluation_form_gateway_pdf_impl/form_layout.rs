use crate::evaluation_form::{Evaluation, EvaluationFormDetails, TestType};
use crate::musician::Instrument;
use lopdf::content::{Content, Operation};

use super::text_drawing::{
    BOLD_FONT_RESOURCE_NAME, FONT_RESOURCE_NAME, Field, TextPlacement, draw, draw_text, winansi,
};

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

pub fn form_page_overlay(details: &EvaluationFormDetails) -> Content<Vec<Operation>> {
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

pub fn practical_test_page_overlay(evaluation: &Evaluation) -> Content<Vec<Operation>> {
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
        } => test_type_marks(&row_of(*test_type), *practical_only),
        Evaluation::MsaConclusion => draw_text(
            &TextPlacement {
                font: BOLD_FONT_RESOURCE_NAME,
                size: MSA_CONCLUSION_FONT_SIZE,
                x: MSA_CONCLUSION_X,
                baseline_from_top: OFFICIALIZATION_ROW_BASELINE,
            },
            winansi(MSA_CONCLUSION),
        )
        .to_vec(),
    }
}

fn test_type_marks(row: &TestTypeRow, practical_only: bool) -> Vec<Operation> {
    let mark: [Operation; 5] = draw_text(
        &TextPlacement {
            font: FONT_RESOURCE_NAME,
            size: TEST_TYPE_MARK_FONT_SIZE,
            x: TEST_TYPE_MARK_X,
            baseline_from_top: row.baseline_from_top,
        },
        b"X".to_vec(),
    );
    let note: Option<[Operation; 5]> = practical_only.then(|| practical_only_note(row));

    mark.into_iter().chain(note.into_iter().flatten()).collect()
}

fn practical_only_note(row: &TestTypeRow) -> [Operation; 5] {
    draw_text(
        &TextPlacement {
            font: FONT_RESOURCE_NAME,
            size: PRACTICAL_ONLY_FONT_SIZE,
            x: row.label_end + PRACTICAL_ONLY_GAP,
            baseline_from_top: row.baseline_from_top,
        },
        winansi(PRACTICAL_ONLY_NOTE),
    )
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

struct TestTypeRow {
    baseline_from_top: f32,
    label_end: f32,
}

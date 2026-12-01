use std::iter::once;

use super::form_elements::{band, filled_in, page, picture, rule, text};
use super::instrument_names::instrument_name;
use crate::evaluation_form::{
    Element, Evaluation, EvaluationFormDetails, FormImage, FormPage, TestType, Typeface,
};

const TITLE: &str = "FICHA DE AVALIAÇÃO DE CANDIDATO A MÚSICO";
const TITLE_SIZE: f32 = 15.99;
const TEST_TYPE_SIZE: f32 = 14.09;
// The gap between the parentheses of a test type only fits an X this small.
const TEST_TYPE_MARK_SIZE: f32 = 11.0;
const TEST_TYPE_MARK_X: f32 = 169.0;
const PRACTICAL_ONLY_NOTE: &str = "(Somente Prática Instrumental)";
const PRACTICAL_ONLY_GAP: f32 = 4.0;
// Any larger and the note crosses the frame on the longest row, Reunião de Jovens e Menores.
const PRACTICAL_ONLY_SIZE: f32 = 13.0;
const LABEL_SIZE: f32 = 9.01;
const CONSENT_SIZE: f32 = 8.50;
const CONSENT: [&str; 2] = [
    "\"Autorizo a Congregação Cristã no Brasil – CCB a tratar meus dados pessoais, inclusive sensíveis, para a gestão da Música, os",
    "quais não serão divulgados a terceiros\".",
];
const VALUE_SIZE: f32 = 10.0;
const TEST_DATE_FORMAT: &str = "%d/%m/%Y";
const MSA_CONCLUSION: &str = "CONCLUSÃO MSA";
const MSA_CONCLUSION_SIZE: f32 = 14.0;
// Written on the Oficialização row, to the right of its label.
const MSA_CONCLUSION_POSITION: (f32, f32) = (379.5, 123.00);
const TEST_TYPE_ROWS: [TestTypeRow; 5] = [
    TestTypeRow {
        test_type: TestType::YouthService,
        label: "(  ) Reunião de Jovens e Menores",
        x: 163.73,
        baseline: 74.49,
        label_end: 385.87,
    },
    TestTypeRow {
        test_type: TestType::OfficialService,
        label: "(  ) Culto Oficial",
        x: 163.73,
        baseline: 99.50,
        label_end: 267.33,
    },
    TestTypeRow {
        test_type: TestType::Officialization,
        label: "(  ) Oficialização",
        x: 163.70,
        baseline: 123.00,
        label_end: 270.50,
    },
    TestTypeRow {
        test_type: TestType::Exchange,
        label: "(  ) Troca",
        x: 163.76,
        baseline: 148.31,
        label_end: 223.00,
    },
    TestTypeRow {
        test_type: TestType::Return,
        label: "(  ) Retorno",
        x: 163.73,
        baseline: 171.52,
        label_end: 238.54,
    },
];

pub fn compose(details: &EvaluationFormDetails) -> FormPage {
    page([header(&details.evaluation), identification(details)].concat())
}

fn header(evaluation: &Evaluation) -> Vec<Element> {
    let frame: [Element; 10] = [
        rule((14.02, 22.91), (2.16, 160.28)),
        rule((14.02, 22.91), (567.78, 2.16)),
        rule((156.63, 22.91), (2.16, 160.04)),
        rule((16.18, 22.91), (0.24, 31.00)),
        rule((579.40, 22.91), (2.16, 160.28)),
        rule((156.63, 51.26), (425.17, 2.16)),
        rule((14.02, 180.55), (567.78, 2.16)),
        rule((14.02, 182.71), (2.64, 0.48)),
        rule((579.40, 182.71), (2.40, 0.48)),
        picture(FormImage::CcbLogo, (25.60, 70.19), (123.59, 62.50)),
    ];
    let title: Element = text(Typeface::ArialBold, TITLE_SIZE, (171.18, 45.38), TITLE);

    frame
        .into_iter()
        .chain([title])
        .chain(
            TEST_TYPE_ROWS
                .iter()
                .flat_map(|row| row.drawn_for(evaluation)),
        )
        .chain(msa_conclusion(evaluation))
        .collect()
}

fn msa_conclusion(evaluation: &Evaluation) -> Option<Element> {
    matches!(evaluation, Evaluation::MsaConclusion).then(|| {
        text(
            Typeface::ArialBold,
            MSA_CONCLUSION_SIZE,
            MSA_CONCLUSION_POSITION,
            MSA_CONCLUSION,
        )
    })
}

fn identification(details: &EvaluationFormDetails) -> Vec<Element> {
    [
        identification_frame().to_vec(),
        identification_labels().to_vec(),
        identification_values(details),
        consent().to_vec(),
    ]
    .concat()
}

const fn identification_frame() -> [Element; 20] {
    [
        rule((13.54, 190.88), (2.40, 95.88)),
        rule((13.54, 190.88), (568.50, 2.16)),
        rule((284.83, 190.88), (0.96, 30.28)),
        rule((480.97, 190.88), (0.96, 30.28)),
        rule((579.40, 190.88), (2.16, 95.88)),
        rule((581.56, 190.88), (0.24, 13.22)),
        band((15.94, 193.04), (268.88, 10.57)),
        band((285.79, 193.28), (195.18, 10.57)),
        band((481.93, 193.28), (97.47, 10.57)),
        rule((13.54, 219.96), (568.26, 0.96)),
        rule((174.15, 219.96), (0.96, 30.04)),
        rule((323.96, 219.96), (0.96, 30.04)),
        band((15.94, 220.92), (158.21, 11.29)),
        band((175.11, 221.16), (148.85, 11.05)),
        band((324.92, 221.16), (254.48, 11.05)),
        rule((13.54, 248.31), (568.50, 1.44)),
        band((15.94, 249.99), (563.45, 34.12)),
        rule((13.54, 284.12), (568.50, 2.16)),
        rule((13.54, 286.28), (2.64, 0.48)),
        rule((579.40, 286.28), (2.64, 0.48)),
    ]
}

fn identification_labels() -> [Element; 6] {
    [
        label((17.18, 202.71), "Nome do Candidato"),
        label((287.09, 202.71), "Instrumento"),
        label((483.22, 202.71), "Data do Teste"),
        label((17.18, 230.68), "Comum Congregação"),
        // As misspelt on the original form.
        label((176.06, 230.68), "Municícpio"),
        label((326.61, 230.46), "Encarregado"),
    ]
}

fn identification_values(details: &EvaluationFormDetails) -> Vec<Element> {
    let instrument: &str = details.instrument.as_ref().map_or("", instrument_name);
    let test_date: String = details.test_date.format(TEST_DATE_FORMAT).to_string();

    [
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

fn consent() -> [Element; 2] {
    let [first_line, second_line] = CONSENT;

    [
        text(
            Typeface::LiberationSansBold,
            CONSENT_SIZE,
            (17.66, 263.08),
            first_line,
        ),
        text(
            Typeface::LiberationSansBold,
            CONSENT_SIZE,
            (17.66, 275.84),
            second_line,
        ),
    ]
}

fn label(position: (f32, f32), name: &str) -> Element {
    text(Typeface::ArialBold, LABEL_SIZE, position, name)
}

struct TestTypeRow {
    test_type: TestType,
    label: &'static str,
    x: f32,
    baseline: f32,
    label_end: f32,
}

impl TestTypeRow {
    fn drawn_for(&self, evaluation: &Evaluation) -> Vec<Element> {
        let label: Element = text(
            Typeface::ArialBold,
            TEST_TYPE_SIZE,
            (self.x, self.baseline),
            self.label,
        );
        let marks: Vec<Element> = match evaluation {
            Evaluation::Test {
                test_type,
                practical_only,
                ..
            } if *test_type == self.test_type => self.marks(*practical_only),
            Evaluation::Test { .. } | Evaluation::MsaConclusion => Vec::new(),
        };

        once(label).chain(marks).collect()
    }

    fn marks(&self, practical_only: bool) -> Vec<Element> {
        let mark: Element = text(
            Typeface::Arial,
            TEST_TYPE_MARK_SIZE,
            (TEST_TYPE_MARK_X, self.baseline),
            "X",
        );
        let note: Option<Element> = practical_only.then(|| {
            text(
                Typeface::Arial,
                PRACTICAL_ONLY_SIZE,
                (self.label_end + PRACTICAL_ONLY_GAP, self.baseline),
                PRACTICAL_ONLY_NOTE,
            )
        });

        once(mark).chain(note).collect()
    }
}

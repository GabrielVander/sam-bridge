#![allow(clippy::expect_used)]

use chrono::NaiveDate;
use lib_test_request::{FormTypesetter, RenderedForm, TestRequest, TypstTypesetter};

#[test]
fn the_form_identifies_the_student_their_congregation_instrument_and_method() {
    let request = TestRequest {
        student: "Maria Silva".to_owned(),
        congregation: "Jardim Esperança".to_owned(),
        instrument: "Violino".to_owned(),
        method: "Laoureux 1".to_owned(),
        ..blank_request()
    };

    let text = pdf_text_of(&typeset(&request));

    for field in ["Maria Silva", "Jardim Esperança", "Violino", "Laoureux 1"] {
        assert!(text.contains(field), "{field} missing from {text}");
    }
}

#[test]
fn the_form_is_dated_day_month_and_year() {
    let request = TestRequest {
        date: NaiveDate::from_ymd_opt(2026, 3, 7).expect("a valid date"),
        ..blank_request()
    };

    let text = pdf_text_of(&typeset(&request));

    assert!(text.contains("07/03/2026"), "{text}");
}

fn typeset(request: &TestRequest) -> RenderedForm {
    TypstTypesetter::new().typeset(request).expect("typeset")
}

fn pdf_text_of(form: &RenderedForm) -> String {
    pdf_extract::extract_text_from_mem(&form.pdf).expect("extracts")
}

fn blank_request() -> TestRequest {
    TestRequest {
        date: NaiveDate::default(),
        student: String::new(),
        congregation: String::new(),
        instrument: String::new(),
        method: String::new(),
        kind: None,
    }
}

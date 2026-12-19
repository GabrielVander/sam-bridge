#![allow(clippy::expect_used)]

use std::sync::Arc;

use chrono::NaiveDate;
use lib_test_request::{
    FormTypesetterGateway, RenderTestRequestUseCase, RenderedForm, TestRequest, TypesettingError,
};
use pretty_assertions::assert_eq;

#[test]
fn a_request_is_rendered_as_its_typeset_form() {
    let typeset = RenderedForm {
        pdf: b"%PDF of Maria".to_vec(),
        preview: b"PNG of Maria".to_vec(),
    };
    let typesetter = Arc::new(FakeTypesetter::answering(Ok(typeset.clone())));

    let rendered = RenderTestRequestUseCase::new(typesetter.clone()).execute(&request_of("Maria"));

    assert_eq!(rendered, Ok(typeset));
    assert_eq!(typesetter.typeset_students(), vec!["Maria".to_owned()]);
}

#[test]
fn a_failure_to_typeset_keeps_its_reason() {
    let unreadable_font = TypesettingError {
        details: "unreadable font".to_owned(),
    };
    let typesetter = Arc::new(FakeTypesetter::answering(Err(unreadable_font.clone())));

    let rendered = RenderTestRequestUseCase::new(typesetter).execute(&request_of("Maria"));

    assert_eq!(rendered, Err(unreadable_font));
}

fn request_of(student: &str) -> TestRequest {
    TestRequest {
        date: NaiveDate::default(),
        locality: String::new(),
        student: student.to_owned(),
        congregation: String::new(),
        instrument: String::new(),
        method: String::new(),
        kind: None,
    }
}

struct FakeTypesetter {
    answer: Result<RenderedForm, TypesettingError>,
    typeset: std::sync::Mutex<Vec<String>>,
}

impl FakeTypesetter {
    fn answering(answer: Result<RenderedForm, TypesettingError>) -> Self {
        Self {
            answer,
            typeset: std::sync::Mutex::default(),
        }
    }

    fn typeset_students(&self) -> Vec<String> {
        self.typeset.lock().expect("unpoisoned").clone()
    }
}

impl FormTypesetterGateway for FakeTypesetter {
    fn typeset(&self, request: &TestRequest) -> Result<RenderedForm, TypesettingError> {
        self.typeset
            .lock()
            .expect("unpoisoned")
            .push(request.student.clone());
        self.answer.clone()
    }
}

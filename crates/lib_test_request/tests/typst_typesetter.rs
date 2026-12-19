#![allow(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use chrono::NaiveDate;
use lib_test_request::{
    FormTemplate, FormTypesetterGateway, RenderedForm, RequestKind, TestRequest, TypstTypesetter,
};
use pretty_assertions::assert_eq;

// Centres of the request kind boxes, in pixels at 110 dpi on the original form.
const YOUTH_MEETING_BOX: (f64, f64) = (219.0, 487.5);
const OFFICIAL_SERVICE_BOX: (f64, f64) = (219.0, 511.5);
const INSTRUMENT_CHANGE_BOX: (f64, f64) = (219.0, 535.5);
const FORM_DOTS_PER_INCH: f64 = 110.0;
const A4_WIDTH_IN_INCHES: f64 = 210.0 / 25.4;
const DARK: u8 = 128;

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

#[test]
fn only_the_box_of_the_requested_kind_is_marked() {
    let kinds = [
        RequestKind::YouthMeeting,
        RequestKind::OfficialService,
        RequestKind::InstrumentChange {
            from: String::new(),
            to: String::new(),
        },
    ];

    let marked = kinds.map(|kind| marked_boxes_of(Some(kind)));

    assert_eq!(
        marked,
        [
            [true, false, false],
            [false, true, false],
            [false, false, true]
        ]
    );
}

#[test]
fn no_box_is_marked_without_a_requested_kind() {
    assert_eq!(marked_boxes_of(None), [false, false, false]);
}

#[test]
fn an_instrument_change_names_both_instruments() {
    let request = TestRequest {
        kind: Some(RequestKind::InstrumentChange {
            from: "Clarinete".to_owned(),
            to: "Fagote".to_owned(),
        }),
        ..blank_request()
    };

    let text = pdf_text_of(&typeset(&request));

    assert!(
        text.contains("Clarinete") && text.contains("Fagote"),
        "{text}"
    );
}

#[test]
fn the_form_names_the_locality_it_is_requested_from() {
    let request = TestRequest {
        locality: "Campinas".to_owned(),
        ..blank_request()
    };

    let text = pdf_text_of(&typeset(&request));

    assert!(text.contains("Campinas"), "{text}");
}

#[test]
fn a_blank_request_is_typeset_as_the_bare_accented_form() {
    let text = pdf_text_of(&typeset(&blank_request()));

    for heading in ["PEDIDO DE TESTE PARA MÚSICO", "CONGREGAÇÃO:", "ANCIÃO:"] {
        assert!(text.contains(heading), "{heading} missing from {text}");
    }
}

#[test]
fn a_form_that_does_not_compile_fails_with_typst_s_diagnosis() {
    let broken = FormTemplate::new("#undefined-field");

    let result = TypstTypesetter::new(broken).typeset(&blank_request());

    assert!(
        result.is_err_and(|error| error.details.contains("undefined-field")),
        "the diagnosis names what is wrong"
    );
}

#[test]
fn a_form_file_outside_the_form_root_fails() {
    let escaping = FormTemplate::new("").with_file("/../logo.png", Vec::new());

    let result = TypstTypesetter::new(escaping).typeset(&blank_request());

    assert!(result.is_err());
}

#[test]
fn a_form_cannot_read_today_s_date_from_the_clock() {
    let clock_reading = FormTemplate::new("#datetime.today().display()");

    let result = TypstTypesetter::new(clock_reading).typeset(&blank_request());

    assert!(result.is_err());
}

fn typeset(request: &TestRequest) -> RenderedForm {
    TypstTypesetter::new(FormTemplate::test_request())
        .typeset(request)
        .expect("typeset")
}

fn marked_boxes_of(kind: Option<RequestKind>) -> [bool; 3] {
    let preview = Preview::of(&typeset(&TestRequest {
        kind,
        ..blank_request()
    }));

    [
        YOUTH_MEETING_BOX,
        OFFICIAL_SERVICE_BOX,
        INSTRUMENT_CHANGE_BOX,
    ]
    .map(|centre| preview.is_dark_at(centre))
}

fn pdf_text_of(form: &RenderedForm) -> String {
    pdf_extract::extract_text_from_mem(&form.pdf).expect("extracts")
}

fn blank_request() -> TestRequest {
    TestRequest {
        date: NaiveDate::default(),
        locality: String::new(),
        student: String::new(),
        congregation: String::new(),
        instrument: String::new(),
        method: String::new(),
        kind: None,
    }
}

struct Preview {
    pixels: Vec<u8>,
    width: usize,
    channels: usize,
}

impl Preview {
    fn of(form: &RenderedForm) -> Self {
        let mut reader = png::Decoder::new(std::io::Cursor::new(&form.preview))
            .read_info()
            .expect("a png");
        let mut pixels = vec![0; reader.output_buffer_size().expect("sized")];
        let frame = reader.next_frame(&mut pixels).expect("a frame");

        Self {
            width: usize::try_from(frame.width).expect("fits"),
            channels: frame.color_type.samples(),
            pixels,
        }
    }

    fn is_dark_at(&self, (x, y): (f64, f64)) -> bool {
        let scale = f64::from(u32::try_from(self.width).expect("fits"))
            / (A4_WIDTH_IN_INCHES * FORM_DOTS_PER_INCH);
        let column = pixel_at(x * scale);
        let row = pixel_at(y * scale);

        self.pixels[(row * self.width + column) * self.channels] < DARK
    }
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::as_conversions
)]
const fn pixel_at(position: f64) -> usize {
    position.round() as usize
}

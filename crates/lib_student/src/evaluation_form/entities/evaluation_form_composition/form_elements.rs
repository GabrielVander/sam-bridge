use crate::evaluation_form::{Element, FormImage, FormPage, Typeface};

// The size of the original form's pages, in points.
const PAGE_WIDTH: f32 = 595.474;
const PAGE_HEIGHT: f32 = 842.23;
const BLACK: u8 = 0;
const LABEL_GREY: u8 = 217;

pub const fn page(elements: Vec<Element>) -> FormPage {
    FormPage {
        width: PAGE_WIDTH,
        height: PAGE_HEIGHT,
        elements,
    }
}

pub fn text(typeface: Typeface, size: f32, (x, baseline): (f32, f32), text: &str) -> Element {
    Element::Text {
        text: text.to_owned(),
        typeface,
        size,
        x,
        baseline,
        fit_width: None,
    }
}

/// A value written in capitals, shrunk if wider than its box.
pub fn filled_in(size: f32, (x, baseline): (f32, f32), width: f32, value: &str) -> Element {
    Element::Text {
        text: value.to_uppercase(),
        typeface: Typeface::Arial,
        size,
        x,
        baseline,
        fit_width: Some(width),
    }
}

/// A black line or frame side.
pub const fn rule((x, y): (f32, f32), (width, height): (f32, f32)) -> Element {
    Element::Rectangle {
        x,
        y,
        width,
        height,
        lightness: BLACK,
    }
}

/// The grey behind the labels of the form.
pub const fn band((x, y): (f32, f32), (width, height): (f32, f32)) -> Element {
    Element::Rectangle {
        x,
        y,
        width,
        height,
        lightness: LABEL_GREY,
    }
}

pub const fn picture(image: FormImage, (x, y): (f32, f32), (width, height): (f32, f32)) -> Element {
    Element::Image {
        image,
        x,
        y,
        width,
        height,
    }
}

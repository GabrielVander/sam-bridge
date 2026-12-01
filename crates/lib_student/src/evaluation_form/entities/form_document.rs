#[derive(Debug, PartialEq, Clone)]
pub struct FormDocument {
    pub pages: Vec<FormPage>,
}

/// A page sized in points, whose elements are placed in points from its top left corner.
#[derive(Debug, PartialEq, Clone)]
pub struct FormPage {
    pub width: f32,
    pub height: f32,
    pub elements: Vec<Element>,
}

#[derive(Debug, PartialEq, Clone)]
pub enum Element {
    Text {
        text: String,
        typeface: Typeface,
        size: f32,
        x: f32,
        baseline: f32,
    },
}

/// The faces of the original form, which renderers may substitute with metric-compatible ones.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Typeface {
    Arial,
    ArialBold,
    Calibri,
    CalibriBold,
    TimesNewRoman,
    TimesNewRomanBold,
    LiberationSansBold,
}

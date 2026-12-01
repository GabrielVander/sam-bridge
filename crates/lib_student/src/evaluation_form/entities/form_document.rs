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
    /// Text whose pen starts at `x` on its `baseline`, shrunk from `size` if it would be wider than `fit_width`.
    Text {
        text: String,
        typeface: Typeface,
        size: f32,
        x: f32,
        baseline: f32,
        fit_width: Option<f32>,
    },
    /// A filled area, from black (lightness 0) to white (255). Lines and frames are thin rectangles.
    Rectangle {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        lightness: u8,
    },
    /// A picture stretched to fill its box.
    Image {
        image: FormImage,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    },
}

/// The pictures of the form, which each renderer supplies.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum FormImage {
    CcbLogo,
}

/// The faces of the original form, which renderers may substitute with metric-compatible ones.
#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub enum Typeface {
    Arial,
    ArialBold,
    Calibri,
    CalibriBold,
    TimesNewRoman,
    TimesNewRomanBold,
    LiberationSansBold,
}

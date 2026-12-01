#[derive(Debug, PartialEq, Clone)]
pub struct FormDocument {
    pub pages: Vec<FormPage>,
}

/// A page sized in points.
#[derive(Debug, PartialEq, Clone)]
pub struct FormPage {
    pub width: f32,
    pub height: f32,
}

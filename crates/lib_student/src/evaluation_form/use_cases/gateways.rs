use thiserror::Error;

use crate::evaluation_form::FormDocument;

pub trait EvaluationFormRenderer: Send + Sync {
    fn render(&self, document: &FormDocument) -> Result<Vec<u8>, EvaluationFormRenderingError>;
}

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum EvaluationFormRenderingError {
    #[error("Unable to render the evaluation form: {details}")]
    UnableToRender { details: String },
}

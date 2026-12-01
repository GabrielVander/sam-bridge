use thiserror::Error;

use crate::evaluation_form::{EvaluationFormDetails, EvaluationFormDocument, FormDocument};

pub trait EvaluationFormGateway: Send + Sync {
    fn render(
        &self,
        details: &EvaluationFormDetails,
    ) -> Result<EvaluationFormDocument, EvaluationFormGatewayError>;
}

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum EvaluationFormGatewayError {
    #[error("Unable to render the evaluation form: {details}")]
    UnableToRender { details: String },
}

pub trait EvaluationFormRenderer: Send + Sync {
    fn render(&self, document: &FormDocument) -> Result<Vec<u8>, EvaluationFormRenderingError>;
}

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum EvaluationFormRenderingError {
    #[error("Unable to render the evaluation form: {details}")]
    UnableToRender { details: String },
}

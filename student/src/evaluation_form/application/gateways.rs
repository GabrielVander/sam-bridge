use thiserror::Error;

use crate::evaluation_form::domain::entities::{EvaluationFormDetails, EvaluationFormDocument};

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

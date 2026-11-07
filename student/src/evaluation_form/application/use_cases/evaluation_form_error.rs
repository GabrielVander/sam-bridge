use thiserror::Error;

use crate::evaluation_form::application::gateways::EvaluationFormGatewayError;
use crate::roster::application::gateways::StudentGatewayError;

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum EvaluationFormError {
    #[error(transparent)]
    Students(#[from] StudentGatewayError),
    #[error("The student is not among the available records")]
    StudentNotFound,
    #[error("The test date is not a date on the calendar")]
    InvalidTestDate,
    #[error(transparent)]
    Rendering(#[from] EvaluationFormGatewayError),
}

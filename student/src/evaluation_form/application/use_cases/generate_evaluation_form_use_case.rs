use std::sync::Arc;

use thiserror::Error;

use crate::evaluation_form::{
    application::gateways::{EvaluationFormGateway, EvaluationFormGatewayError},
    domain::entities::{EvaluationFormDetails, EvaluationFormDocument},
};
use crate::roster::application::gateways::{StudentGateway, StudentGatewayError};
use crate::roster::domain::entities::{Student, StudentPosition};
use crate::shared::domain::entities::{Instrument, StudentId};

#[derive(Clone)]
pub struct GenerateEvaluationFormUseCase {
    student_gateway: Arc<dyn StudentGateway>,
    evaluation_form_gateway: Arc<dyn EvaluationFormGateway>,
}

impl GenerateEvaluationFormUseCase {
    pub fn new(
        student_gateway: Arc<dyn StudentGateway>,
        evaluation_form_gateway: Arc<dyn EvaluationFormGateway>,
    ) -> Self {
        Self {
            student_gateway,
            evaluation_form_gateway,
        }
    }

    pub fn execute(
        &self,
        id: &StudentId,
    ) -> Result<EvaluationFormDocument, GenerateEvaluationFormError> {
        let student: Student = self
            .student_gateway
            .get_available_records()?
            .into_iter()
            .find(|student| student.id == *id)
            .ok_or(GenerateEvaluationFormError::StudentNotFound)?;

        let instrument: Option<Instrument> = match student.position {
            StudentPosition::Musician { instrument, .. } => instrument,
            StudentPosition::Organist { .. }
            | StudentPosition::GemSecretary
            | StudentPosition::Unknown(_) => None,
        };

        Ok(self
            .evaluation_form_gateway
            .render(&EvaluationFormDetails {
                candidate_name: student.name,
                instrument,
                congregation: student.location.congregation,
                municipality: student.location.municipality,
            })?)
    }
}

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum GenerateEvaluationFormError {
    #[error(transparent)]
    Students(#[from] StudentGatewayError),
    #[error("The student is not among the available records")]
    StudentNotFound,
    #[error(transparent)]
    Rendering(#[from] EvaluationFormGatewayError),
}

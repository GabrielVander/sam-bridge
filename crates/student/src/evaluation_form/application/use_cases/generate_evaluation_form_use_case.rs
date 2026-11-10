use std::sync::Arc;

use chrono::NaiveDate;

use crate::evaluation_form::{
    application::{
        gateways::EvaluationFormGateway,
        use_cases::{EvaluationFormError, find_student::find_student},
    },
    domain::entities::{Evaluation, EvaluationFormDetails, EvaluationFormDocument},
};
use crate::musician::domain::entities::{Instrument, StudentId};
use crate::roster::application::gateways::StudentGateway;
use crate::roster::domain::entities::{Student, StudentPosition};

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
        test_date: NaiveDate,
        evaluation: Evaluation,
    ) -> Result<EvaluationFormDocument, EvaluationFormError> {
        let student: Student = find_student(self.student_gateway.as_ref(), id)?;

        let instrument: Option<Instrument> = match evaluation {
            Evaluation::Test { .. } => instrument_of(student.position),
            Evaluation::MsaConclusion => None,
        };

        Ok(self
            .evaluation_form_gateway
            .render(&EvaluationFormDetails {
                candidate_name: student.name,
                instrument,
                congregation: student.location.congregation,
                municipality: student.location.municipality,
                test_date,
                evaluation,
            })?)
    }
}

fn instrument_of(position: StudentPosition) -> Option<Instrument> {
    match position {
        StudentPosition::Musician { instrument, .. } => instrument,
        StudentPosition::Organist { .. }
        | StudentPosition::GemSecretary
        | StudentPosition::Unknown(_) => None,
    }
}

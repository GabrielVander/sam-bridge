use std::sync::Arc;

use chrono::NaiveDate;

use super::find_student::find_student;
use crate::evaluation_form::{
    CalendarDate, Evaluation, EvaluationFormDetails, EvaluationFormDocument, EvaluationFormError,
    EvaluationFormRenderer, compose, file_name_for,
};
use crate::musician::{Instrument, StudentId};
use crate::roster::{Student, StudentGateway, StudentPosition};

#[derive(Clone)]
pub struct GenerateEvaluationFormUseCase {
    student_gateway: Arc<dyn StudentGateway>,
    renderer: Arc<dyn EvaluationFormRenderer>,
}

impl GenerateEvaluationFormUseCase {
    pub fn new(
        student_gateway: Arc<dyn StudentGateway>,
        renderer: Arc<dyn EvaluationFormRenderer>,
    ) -> Self {
        Self {
            student_gateway,
            renderer,
        }
    }

    pub fn execute(
        &self,
        id: &StudentId,
        test_date: CalendarDate,
        evaluation: Evaluation,
    ) -> Result<EvaluationFormDocument, EvaluationFormError> {
        let test_date: NaiveDate = test_date.try_into()?;
        let student: Student = find_student(self.student_gateway.as_ref(), id)?;

        let instrument: Option<Instrument> = match evaluation {
            Evaluation::Test { .. } => instrument_of(student.position),
            Evaluation::MsaConclusion => None,
        };

        let details: EvaluationFormDetails = EvaluationFormDetails {
            candidate_name: student.name,
            instrument,
            congregation: student.location.congregation,
            municipality: student.location.municipality,
            test_date,
            evaluation,
        };

        Ok(EvaluationFormDocument {
            pdf_bytes: self.renderer.render(&compose(&details))?,
            file_name: file_name_for(&details.candidate_name),
        })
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

use crate::evaluation_form::EvaluationFormError;
use crate::musician::StudentId;
use crate::roster::{Student, StudentGateway};

pub fn find_student(
    gateway: &dyn StudentGateway,
    id: &StudentId,
) -> Result<Student, EvaluationFormError> {
    gateway
        .get_available_records()?
        .into_iter()
        .find(|student| student.id == *id)
        .ok_or(EvaluationFormError::StudentNotFound)
}

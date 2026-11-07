use crate::evaluation_form::application::use_cases::EvaluationFormError;
use crate::roster::application::gateways::StudentGateway;
use crate::roster::domain::entities::Student;
use crate::shared::domain::entities::StudentId;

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

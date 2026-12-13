use std::sync::Arc;

use lib_student::{
    RetrieveAllAvailableStudentsUseCase, Student, StudentGateway, StudentGatewayError, StudentId,
    StudentPosition,
};
use pretty_assertions::assert_eq;

#[test]
fn every_available_student_is_retrieved() {
    let students = vec![student("1", "Student A"), student("2", "Student B")];

    let result = retrieve_from(Ok(students.clone()));

    assert_eq!(result, Ok(students));
}

#[test]
fn a_failure_to_retrieve_students_keeps_its_reason() {
    let missing_table = StudentGatewayError::UnexpectedResponse {
        details: "missing table".to_owned(),
    };

    let result = retrieve_from(Err(missing_table.clone()));

    assert_eq!(result, Err(missing_table));
}

fn retrieve_from(
    answer: Result<Vec<Student>, StudentGatewayError>,
) -> Result<Vec<Student>, StudentGatewayError> {
    RetrieveAllAvailableStudentsUseCase::new(Arc::new(FakeSam(answer))).execute()
}

struct FakeSam(Result<Vec<Student>, StudentGatewayError>);

impl StudentGateway for FakeSam {
    fn get_available_records(&self) -> Result<Vec<Student>, StudentGatewayError> {
        self.0.clone()
    }
}

fn student(id: &str, name: &str) -> Student {
    Student {
        id: StudentId::new(id.to_owned()),
        name: name.to_owned(),
        position: StudentPosition::GemSecretary,
        location: "Some Location".to_owned(),
    }
}

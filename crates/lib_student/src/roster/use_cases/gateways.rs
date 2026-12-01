use lib_shared_kernel::failure_kind::FailureKind;
use thiserror::Error;

use crate::roster::Student;

pub trait StudentGateway: Send + Sync {
    fn get_available_records(&self) -> Result<Vec<Student>, StudentGatewayError>;
}

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum StudentGatewayError {
    #[error("Unable to retrieve student records: {details}")]
    UnableToPerformOperation { kind: FailureKind, details: String },
}

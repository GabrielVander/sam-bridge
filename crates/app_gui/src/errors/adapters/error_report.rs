use lib_authentication::{AuthorizationError, LogoutError, SaveCredentialGatewayError};
use lib_student::{
    AssessError, AssessStudentProgressError, MusicianProfileGatewayError, StudentGatewayError,
    StudentLessonsGatewayError,
};
use lib_test_request::{StudentRecordGatewayError, TypesettingError};

use crate::test_request::adapters::test_request_state::ImpossibleDate;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorReportDto {
    pub kind: ErrorKindDto,
    pub details: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorKindDto {
    Network,
    UnexpectedResponse,
    SessionExpired,
    LocalStorage,
    Unknown,
}

impl From<AuthorizationError> for ErrorReportDto {
    fn from(error: AuthorizationError) -> Self {
        match error {
            AuthorizationError::Transient { details } => {
                Self::from_failure(ErrorKindDto::Network, details)
            }
            AuthorizationError::UnexpectedResponse { details } => {
                Self::from_failure(ErrorKindDto::UnexpectedResponse, details)
            }
        }
    }
}

impl From<SaveCredentialGatewayError> for ErrorReportDto {
    fn from(error: SaveCredentialGatewayError) -> Self {
        Self::describing(ErrorKindDto::LocalStorage, &error)
    }
}

impl From<LogoutError> for ErrorReportDto {
    fn from(error: LogoutError) -> Self {
        Self::describing(ErrorKindDto::LocalStorage, &error)
    }
}

impl From<StudentGatewayError> for ErrorReportDto {
    fn from(error: StudentGatewayError) -> Self {
        match error {
            StudentGatewayError::Transient { details } => {
                Self::from_failure(ErrorKindDto::Network, details)
            }
            StudentGatewayError::UnexpectedResponse { details } => {
                Self::from_failure(ErrorKindDto::UnexpectedResponse, details)
            }
            StudentGatewayError::SessionExpired { details } => {
                Self::from_failure(ErrorKindDto::SessionExpired, details)
            }
        }
    }
}

impl From<StudentLessonsGatewayError> for ErrorReportDto {
    fn from(error: StudentLessonsGatewayError) -> Self {
        match error {
            StudentLessonsGatewayError::Transient { details } => {
                Self::from_failure(ErrorKindDto::Network, details)
            }
            StudentLessonsGatewayError::UnexpectedResponse { details } => {
                Self::from_failure(ErrorKindDto::UnexpectedResponse, details)
            }
            StudentLessonsGatewayError::SessionExpired { details } => {
                Self::from_failure(ErrorKindDto::SessionExpired, details)
            }
        }
    }
}

impl From<AssessStudentProgressError> for ErrorReportDto {
    fn from(error: AssessStudentProgressError) -> Self {
        match error {
            AssessStudentProgressError::Lessons(failure) => failure.into(),
            AssessStudentProgressError::Profile(MusicianProfileGatewayError::Transient {
                details,
            }) => Self::from_failure(ErrorKindDto::Network, details),
            AssessStudentProgressError::Profile(
                MusicianProfileGatewayError::UnexpectedResponse { details },
            ) => Self::from_failure(ErrorKindDto::UnexpectedResponse, details),
            AssessStudentProgressError::Profile(MusicianProfileGatewayError::SessionExpired {
                details,
            }) => Self::from_failure(ErrorKindDto::SessionExpired, details),
            AssessStudentProgressError::Profile(MusicianProfileGatewayError::NotFound) => {
                Self::describing(ErrorKindDto::UnexpectedResponse, &error)
            }
            AssessStudentProgressError::Assessment(AssessError::UnpublishedRequirements(_)) => {
                Self::describing(ErrorKindDto::Unknown, &error)
            }
        }
    }
}

impl From<StudentRecordGatewayError> for ErrorReportDto {
    fn from(error: StudentRecordGatewayError) -> Self {
        match error {
            StudentRecordGatewayError::Transient { details } => {
                Self::from_failure(ErrorKindDto::Network, details)
            }
            StudentRecordGatewayError::UnexpectedResponse { details } => {
                Self::from_failure(ErrorKindDto::UnexpectedResponse, details)
            }
            StudentRecordGatewayError::SessionExpired { details } => {
                Self::from_failure(ErrorKindDto::SessionExpired, details)
            }
        }
    }
}

impl From<TypesettingError> for ErrorReportDto {
    fn from(error: TypesettingError) -> Self {
        Self::from_failure(ErrorKindDto::Unknown, error.details)
    }
}

impl From<ImpossibleDate> for ErrorReportDto {
    fn from(error: ImpossibleDate) -> Self {
        Self::describing(ErrorKindDto::Unknown, &error)
    }
}

impl ErrorReportDto {
    fn describing(kind: ErrorKindDto, error: &impl std::error::Error) -> Self {
        Self {
            kind,
            details: error.to_string(),
        }
    }

    const fn from_failure(kind: ErrorKindDto, details: String) -> Self {
        Self { kind, details }
    }
}

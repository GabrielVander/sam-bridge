use lib_authentication::{AuthorizationError, LogoutError, SaveCredentialGatewayError};
use lib_student::{
    AssessError, AssessStudentProgressError, MusicianProfileGatewayError, StudentGatewayError,
    StudentLessonsGatewayError,
};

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
            AuthorizationError::UnableToPerformOperation { kind, details } => {
                Self::from_failure(kind, details)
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
            AssessStudentProgressError::Profile(MusicianProfileGatewayError::NotAMusician)
            | AssessStudentProgressError::NoInstrumentAssigned
            | AssessStudentProgressError::Assessment(
                AssessError::UnknownLevel(_) | AssessError::UnpublishedRequirements(_),
            ) => Self::describing(ErrorKindDto::Unknown, &error),
        }
    }
}

impl ErrorReportDto {
    fn describing(kind: ErrorKindDto, error: &impl std::error::Error) -> Self {
        Self {
            kind,
            details: error.to_string(),
        }
    }

    fn from_failure(kind: impl Into<ErrorKindDto>, details: String) -> Self {
        Self {
            kind: kind.into(),
            details,
        }
    }
}

impl From<lib_student::FailureKind> for ErrorKindDto {
    fn from(kind: lib_student::FailureKind) -> Self {
        match kind {
            lib_student::FailureKind::Transient => Self::Network,
            lib_student::FailureKind::Unexpected => Self::UnexpectedResponse,
            lib_student::FailureKind::SessionExpired => Self::SessionExpired,
        }
    }
}

impl From<lib_authentication::FailureKind> for ErrorKindDto {
    fn from(kind: lib_authentication::FailureKind) -> Self {
        match kind {
            lib_authentication::FailureKind::Transient => Self::Network,
            lib_authentication::FailureKind::Unexpected => Self::UnexpectedResponse,
        }
    }
}

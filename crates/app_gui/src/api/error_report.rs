use lib_authentication::credential::{self, AuthorizationError};
use lib_authentication::logout::LogoutError;
use lib_authentication::remembered_credentials::SaveCredentialGatewayError;
use lib_student::evaluation_form::EvaluationFormError;
use lib_student::gateway_failure;
use lib_student::lessons::{
    AssessError, AssessStudentProgressError, MusicianProfileGatewayError,
    StudentLessonsGatewayError,
};
use lib_student::roster::StudentGatewayError;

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
            StudentGatewayError::UnableToPerformOperation { kind, details } => {
                Self::from_failure(kind, details)
            }
        }
    }
}

impl From<StudentLessonsGatewayError> for ErrorReportDto {
    fn from(error: StudentLessonsGatewayError) -> Self {
        match error {
            StudentLessonsGatewayError::UnableToPerformOperation { kind, details } => {
                Self::from_failure(kind, details)
            }
        }
    }
}

impl From<AssessStudentProgressError> for ErrorReportDto {
    fn from(error: AssessStudentProgressError) -> Self {
        match error {
            AssessStudentProgressError::Profile(
                MusicianProfileGatewayError::UnableToPerformOperation { kind, details },
            )
            | AssessStudentProgressError::Lessons(
                StudentLessonsGatewayError::UnableToPerformOperation { kind, details },
            ) => Self::from_failure(kind, details),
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

impl From<EvaluationFormError> for ErrorReportDto {
    fn from(error: EvaluationFormError) -> Self {
        match error {
            EvaluationFormError::Students(error) => error.into(),
            EvaluationFormError::StudentNotFound => {
                Self::describing(ErrorKindDto::UnexpectedResponse, &error)
            }
            EvaluationFormError::InvalidTestDate | EvaluationFormError::Rendering(_) => {
                Self::describing(ErrorKindDto::Unknown, &error)
            }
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

impl From<gateway_failure::FailureKind> for ErrorKindDto {
    fn from(kind: gateway_failure::FailureKind) -> Self {
        match kind {
            gateway_failure::FailureKind::Transient => Self::Network,
            gateway_failure::FailureKind::Unexpected => Self::UnexpectedResponse,
            gateway_failure::FailureKind::SessionExpired => Self::SessionExpired,
        }
    }
}

impl From<credential::FailureKind> for ErrorKindDto {
    fn from(kind: credential::FailureKind) -> Self {
        match kind {
            credential::FailureKind::Transient => Self::Network,
            credential::FailureKind::Unexpected => Self::UnexpectedResponse,
        }
    }
}

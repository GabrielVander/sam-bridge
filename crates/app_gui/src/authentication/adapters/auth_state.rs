use lib_authentication::{
    LoginError, LoginOutcome, LogoutError, RestoreSessionError, RestoreSessionOutcome,
};

use crate::errors::adapters::error_report::ErrorReportDto;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthState {
    SignedOut,
    Loading,
    SignedIn {
        not_remembered: Option<ErrorReportDto>,
    },
    MissingFields,
    Unauthorized,
    Failure {
        report: ErrorReportDto,
    },
}

impl From<Result<RestoreSessionOutcome, RestoreSessionError>> for AuthState {
    fn from(result: Result<RestoreSessionOutcome, RestoreSessionError>) -> Self {
        match result {
            Ok(RestoreSessionOutcome::Restored) => Self::SignedIn {
                not_remembered: None,
            },
            Ok(
                RestoreSessionOutcome::NoStoredCredentials
                | RestoreSessionOutcome::CredentialsRejected,
            )
            | Err(_) => Self::SignedOut,
        }
    }
}

impl From<Result<LoginOutcome, LoginError>> for AuthState {
    fn from(result: Result<LoginOutcome, LoginError>) -> Self {
        match result {
            Ok(LoginOutcome::LoggedIn) => Self::SignedIn {
                not_remembered: None,
            },
            Ok(LoginOutcome::LoggedInWithoutRemembering(error)) => Self::SignedIn {
                not_remembered: Some(error.into()),
            },
            Err(LoginError::InvalidEmailOrPassword) => Self::Unauthorized,
            Err(LoginError::UnableToPerformAuthorization(error)) => Self::Failure {
                report: error.into(),
            },
        }
    }
}

impl From<Result<(), LogoutError>> for AuthState {
    fn from(result: Result<(), LogoutError>) -> Self {
        match result {
            Ok(()) => Self::SignedOut,
            Err(error) => Self::Failure {
                report: error.into(),
            },
        }
    }
}

use crate::portal::adapters::sam_client::{
    LoginOutcome, SamClient, SamClientError, SamCredentials,
};
use crate::portal::adapters::sam_pages::{SamStudent, StudentLessonsPage};
use crate::portal::infrastructure::pages::{
    self, AuthResponse, DashboardResponse, parse_authentication_response, parse_dashboard_response,
};
use crate::portal::infrastructure::sam_operations::{
    SamOperationError, SamOperations, SamResponse,
};

#[derive(Debug, Clone)]
pub struct SamClientImpl {
    operations: SamOperations,
}

impl SamClientImpl {
    #[must_use]
    pub const fn new(operations: SamOperations) -> Self {
        Self { operations }
    }
}

impl SamClient for SamClientImpl {
    fn login(&self, credentials: &SamCredentials) -> Result<LoginOutcome, SamClientError> {
        let response: SamResponse = self
            .operations
            .authenticate(&credentials.login, &credentials.password)?;

        match parse_authentication_response(&response) {
            AuthResponse::Authenticated => Ok(LoginOutcome::Authenticated),
            AuthResponse::InvalidCredentials => Ok(LoginOutcome::Rejected),
            AuthResponse::Unexpected => Err(SamClientError::UnexpectedResponse {
                context: "Unexpected authentication response".to_string(),
            }),
        }
    }

    fn students(&self) -> Result<Vec<SamStudent>, SamClientError> {
        self.ensure_session_active()?;

        let response: SamResponse = self.operations.students_listing()?;

        pages::parse_students_listing(status_of(&response), &response.body).map_err(|error| {
            SamClientError::UnexpectedResponse {
                context: format!("{error:#}"),
            }
        })
    }

    fn student_lessons(&self, student_id: &str) -> Result<StudentLessonsPage, SamClientError> {
        let response: SamResponse = self.operations.student_lessons(student_id)?;

        let status: reqwest::StatusCode = status_of(&response);

        if status.is_redirection() {
            return Err(SamClientError::SessionExpired);
        }

        pages::parse_student_lessons_page(status, &response.body).map_err(|error| {
            SamClientError::UnexpectedResponse {
                context: format!("{error:#}"),
            }
        })
    }
}

impl SamClientImpl {
    fn ensure_session_active(&self) -> Result<(), SamClientError> {
        let response: SamResponse = self.operations.dashboard()?;

        match parse_dashboard_response(&response) {
            DashboardResponse::Accessed => Ok(()),
            DashboardResponse::Unauthenticated => Err(SamClientError::SessionExpired),
        }
    }
}

fn status_of(response: &SamResponse) -> reqwest::StatusCode {
    reqwest::StatusCode::from_u16(response.status)
        .unwrap_or(reqwest::StatusCode::INTERNAL_SERVER_ERROR)
}

impl From<SamOperationError> for SamClientError {
    fn from(error: SamOperationError) -> Self {
        Self::RequestError {
            source: Box::new(error),
        }
    }
}

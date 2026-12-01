use crate::portal::adapters::sam_client::{
    LoginOutcome, SamClient, SamClientError, SamCredentials,
};
use crate::portal::adapters::sam_pages::{SamStudent, StudentLessonsPage};
use crate::portal::infrastructure::pages::{
    self, AuthResponse, DashboardResponse, PageError, parse_authentication_response,
    parse_dashboard_response,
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
            AuthResponse::Unexpected => Err(PageError::UnrecognisedAuthenticationPage.into()),
        }
    }

    fn students(&self) -> Result<Vec<SamStudent>, SamClientError> {
        self.ensure_session_active()?;

        let response: SamResponse = self.operations.students_listing()?;

        Ok(pages::parse_students_listing(
            response.status,
            &response.body,
        )?)
    }

    fn student_lessons(&self, student_id: &str) -> Result<StudentLessonsPage, SamClientError> {
        let response: SamResponse = self.operations.student_lessons(student_id)?;

        if response.status.is_redirection() {
            return Err(SamClientError::SessionExpired);
        }

        Ok(pages::parse_student_lessons_page(
            response.status,
            &response.body,
        )?)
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

impl From<SamOperationError> for SamClientError {
    fn from(error: SamOperationError) -> Self {
        Self::RequestError {
            source: Box::new(error),
        }
    }
}

impl From<PageError> for SamClientError {
    fn from(error: PageError) -> Self {
        Self::UnexpectedResponse {
            source: Box::new(error),
        }
    }
}

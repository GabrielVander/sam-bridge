pub mod authentication;
pub mod lessons;
pub mod progress;
pub mod roster;

use std::sync::Arc;

use flutter_rust_bridge::frb;
use lib_authentication::{
    LoginAndRememberCredentialsUseCase, LogoutUseCase, RestoreSessionUseCase,
};
use lib_student::{
    AssessStudentProgressUseCase, RetrieveAllAvailableStudentsUseCase,
    RetrieveStudentLessonsUseCase, StudentId,
};

use crate::api::authentication::{LoginOutcomeDto, LogoutOutcomeDto, RestoreSessionOutcomeDto};
use crate::api::lessons::RetrieveStudentLessonsOutcomeDto;
use crate::api::progress::AssessStudentProgressOutcomeDto;
use crate::api::roster::RetrieveAllAvailableStudentsOutcomeDto;
use crate::authentication::adapters::auth_presenter::{AuthPresenter, AuthUseCases};
use crate::authentication::infrastructure::auth_bridge::AuthBridge;

pub struct ApplicationFacade {
    use_cases: UseCases,
    authentication: Arc<AuthPresenter>,
}

impl ApplicationFacade {
    #[frb(ignore)]
    #[must_use]
    pub fn new(use_cases: UseCases) -> Self {
        Self {
            authentication: Arc::new(AuthPresenter::new(AuthUseCases {
                login_and_remember_credentials: use_cases.login_and_remember_credentials.clone(),
                restore_session: use_cases.restore_session.clone(),
                logout: use_cases.logout.clone(),
            })),
            use_cases,
        }
    }

    #[frb(sync)]
    #[must_use]
    pub fn authentication(&self) -> AuthBridge {
        AuthBridge::over(self.authentication.clone())
    }

    #[must_use]
    pub fn login(&self, email: String, password: String) -> LoginOutcomeDto {
        self.use_cases
            .login_and_remember_credentials
            .execute(email, password)
            .into()
    }

    #[must_use]
    pub fn restore_session(&self) -> RestoreSessionOutcomeDto {
        self.use_cases.restore_session.execute().into()
    }

    #[must_use]
    pub fn logout(&self) -> LogoutOutcomeDto {
        self.use_cases.logout.execute().into()
    }

    #[must_use]
    pub fn retrieve_all_available_students(&self) -> RetrieveAllAvailableStudentsOutcomeDto {
        self.use_cases
            .retrieve_all_available_students
            .execute()
            .into()
    }

    #[must_use]
    pub fn retrieve_student_lessons(&self, student_id: String) -> RetrieveStudentLessonsOutcomeDto {
        self.use_cases
            .retrieve_student_lessons
            .execute(&StudentId::new(student_id))
            .into()
    }

    #[must_use]
    pub fn assess_student_progress(&self, student_id: String) -> AssessStudentProgressOutcomeDto {
        self.use_cases
            .assess_student_progress
            .execute(&StudentId::new(student_id))
            .into()
    }
}

#[frb(ignore)]
pub struct UseCases {
    pub login_and_remember_credentials: LoginAndRememberCredentialsUseCase,
    pub restore_session: RestoreSessionUseCase,
    pub logout: LogoutUseCase,
    pub retrieve_all_available_students: RetrieveAllAvailableStudentsUseCase,
    pub retrieve_student_lessons: RetrieveStudentLessonsUseCase,
    pub assess_student_progress: AssessStudentProgressUseCase,
}

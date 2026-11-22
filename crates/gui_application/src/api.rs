pub mod authentication;
pub mod error_report;
pub mod evaluation_form;
pub mod lessons;
pub mod progress;
pub mod roster;

use ::authentication::login::LoginAndRememberCredentialsUseCase;
use ::authentication::logout::LogoutUseCase;
use ::authentication::remembered_credentials::RestoreSessionUseCase;
use student::evaluation_form::{GenerateEvaluationFormUseCase, SuggestEvaluationDefaultsUseCase};
use student::lessons::{AssessStudentProgressUseCase, RetrieveStudentLessonsUseCase};
use student::musician::StudentId;
use student::roster::RetrieveAllAvailableStudentsUseCase;

use crate::api::authentication::{LoginOutcomeDto, LogoutOutcomeDto, RestoreSessionOutcomeDto};
use crate::api::error_report::ErrorReportDto;
use crate::api::evaluation_form::{
    EvaluationDto, GenerateEvaluationFormOutcomeDto, SuggestEvaluationDefaultsOutcomeDto,
};
use crate::api::lessons::{DateDto, RetrieveStudentLessonsOutcomeDto};
use crate::api::progress::AssessStudentProgressOutcomeDto;
use crate::api::roster::RetrieveAllAvailableStudentsOutcomeDto;
use crate::composition::{self, Config};
use flutter_rust_bridge::frb;
use std::path::PathBuf;

pub fn build_main_application(data_directory: String) -> Result<ApplicationFacade, ErrorReportDto> {
    composition::build_application(&Config::production(), &PathBuf::from(data_directory))
        .map_err(ErrorReportDto::from)
}

pub struct ApplicationFacade {
    use_cases: UseCases,
}

impl ApplicationFacade {
    #[frb(ignore)]
    #[must_use]
    pub const fn new(use_cases: UseCases) -> Self {
        Self { use_cases }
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

    #[must_use]
    pub fn suggest_evaluation_defaults(
        &self,
        student_id: String,
    ) -> SuggestEvaluationDefaultsOutcomeDto {
        self.use_cases
            .suggest_evaluation_defaults
            .execute(&StudentId::new(student_id))
            .into()
    }

    #[must_use]
    pub fn generate_evaluation_form(
        &self,
        student_id: String,
        test_date: DateDto,
        evaluation: EvaluationDto,
    ) -> GenerateEvaluationFormOutcomeDto {
        chrono::NaiveDate::try_from(test_date)
            .and_then(|test_date| {
                self.use_cases.generate_evaluation_form.execute(
                    &StudentId::new(student_id),
                    test_date,
                    evaluation.into(),
                )
            })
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
    pub generate_evaluation_form: GenerateEvaluationFormUseCase,
    pub suggest_evaluation_defaults: SuggestEvaluationDefaultsUseCase,
}

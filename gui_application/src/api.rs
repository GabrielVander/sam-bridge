pub mod authentication;
pub mod error_report;
pub mod evaluation_form;
pub mod lessons;
pub mod progress;
pub mod roster;

use ::authentication::application::use_cases::{
    LoginAndRememberCredentialsUseCase, LogoutUseCase, RestoreSessionUseCase,
};
use student::application::use_cases::{
    AssessStudentProgressUseCase, GenerateEvaluationFormUseCase,
    RetrieveAllAvailableStudentsUseCase, RetrieveStudentLessonsUseCase, SuggestTestTypeUseCase,
};
use student::domain::entities::StudentId;

use crate::api::authentication::{LoginOutcomeDto, LogoutOutcomeDto, RestoreSessionOutcomeDto};
use crate::api::error_report::ErrorReportDto;
use crate::api::evaluation_form::{
    EvaluationDto, GenerateEvaluationFormOutcomeDto, SuggestTestTypeOutcomeDto,
};
use crate::api::lessons::DateDto;
use crate::api::lessons::RetrieveStudentLessonsOutcomeDto;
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
    login_and_remember_credentials: LoginAndRememberCredentialsUseCase,
    restore_session: RestoreSessionUseCase,
    logout: LogoutUseCase,
    retrieve_all_available_students: RetrieveAllAvailableStudentsUseCase,
    retrieve_student_lessons: RetrieveStudentLessonsUseCase,
    assess_student_progress: AssessStudentProgressUseCase,
    generate_evaluation_form: GenerateEvaluationFormUseCase,
    suggest_test_type: SuggestTestTypeUseCase,
}

impl ApplicationFacade {
    #[frb(ignore)]
    #[must_use]
    pub const fn new(
        login_and_remember_credentials: LoginAndRememberCredentialsUseCase,
        restore_session: RestoreSessionUseCase,
        logout: LogoutUseCase,
        retrieve_all_available_students: RetrieveAllAvailableStudentsUseCase,
        retrieve_student_lessons: RetrieveStudentLessonsUseCase,
        assess_student_progress: AssessStudentProgressUseCase,
        generate_evaluation_form: GenerateEvaluationFormUseCase,
        suggest_test_type: SuggestTestTypeUseCase,
    ) -> Self {
        Self {
            login_and_remember_credentials,
            restore_session,
            logout,
            retrieve_all_available_students,
            retrieve_student_lessons,
            assess_student_progress,
            generate_evaluation_form,
            suggest_test_type,
        }
    }

    #[must_use]
    pub fn login(&self, email: String, password: String) -> LoginOutcomeDto {
        self.login_and_remember_credentials
            .execute(email, password)
            .into()
    }

    #[must_use]
    pub fn restore_session(&self) -> RestoreSessionOutcomeDto {
        self.restore_session.execute().into()
    }

    #[must_use]
    pub fn logout(&self) -> LogoutOutcomeDto {
        self.logout.execute().into()
    }

    #[must_use]
    pub fn retrieve_all_available_students(&self) -> RetrieveAllAvailableStudentsOutcomeDto {
        self.retrieve_all_available_students.execute().into()
    }

    #[must_use]
    pub fn retrieve_student_lessons(&self, student_id: String) -> RetrieveStudentLessonsOutcomeDto {
        self.retrieve_student_lessons
            .execute(&StudentId::new(student_id))
            .into()
    }

    #[must_use]
    pub fn assess_student_progress(&self, student_id: String) -> AssessStudentProgressOutcomeDto {
        self.assess_student_progress
            .execute(&StudentId::new(student_id))
            .into()
    }

    #[must_use]
    pub fn suggest_test_type(&self, student_id: String) -> SuggestTestTypeOutcomeDto {
        self.suggest_test_type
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
                self.generate_evaluation_form.execute(
                    &StudentId::new(student_id),
                    test_date,
                    evaluation.into(),
                )
            })
            .into()
    }
}

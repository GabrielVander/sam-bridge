//! Not every item here is used by every test binary that includes this
//! module, since each `tests/*.rs` file is compiled separately.
#![allow(dead_code)]

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use authentication::login::{AuthorizationError, AuthorizationResult, AuthorizeCredentialGateway};

use authentication::credential::{Credential, Email, Password};
use authentication::login::LoginAndRememberCredentialsUseCase;
use authentication::logout::LogoutUseCase;
use authentication::remembered_credentials::RestoreSessionUseCase;
use authentication::remembered_credentials::{
    ClearCredentialGateway, ClearCredentialGatewayError, LoadCredentialGateway,
    SaveCredentialGateway, SaveCredentialGatewayError,
};
use gui_application::api::ApplicationFacade;
use gui_application::composition::UseCases;
use student::application::gateways::{
    EvaluationFormGateway, EvaluationFormGatewayError, MusicianProfileGateway,
    MusicianProfileGatewayError, StudentGateway, StudentGatewayError, StudentLessonsGateway,
    StudentLessonsGatewayError,
};
use student::application::use_cases::{
    AssessStudentProgressUseCase, GenerateEvaluationFormUseCase,
    RetrieveAllAvailableStudentsUseCase, RetrieveStudentLessonsUseCase,
    SuggestEvaluationDefaultsUseCase,
};
use student::domain::entities::{
    EvaluationFormDetails, EvaluationFormDocument, MusicianProfile, Student, StudentId,
    StudentLessons,
};

pub struct FakeSam {
    authorization: Result<AuthorizationResult, AuthorizationError>,
    stored_credential: Option<Credential>,
    clear_failure: Option<String>,
    save_failure: Option<String>,
    students: Result<Vec<Student>, StudentGatewayError>,
    musician_profile: Result<MusicianProfile, MusicianProfileGatewayError>,
    lessons: Result<StudentLessons, StudentLessonsGatewayError>,
    rendering: Result<EvaluationFormDocument, EvaluationFormGatewayError>,
    rendered: Arc<Mutex<Option<EvaluationFormDetails>>>,
}

impl Default for FakeSam {
    fn default() -> Self {
        Self {
            authorization: Ok(AuthorizationResult::Authorized),
            stored_credential: None,
            clear_failure: None,
            save_failure: None,
            students: Ok(Vec::new()),
            musician_profile: Err(MusicianProfileGatewayError::NotFound),
            lessons: Ok(StudentLessons::default()),
            rendering: Ok(EvaluationFormDocument {
                file_name: String::new(),
                pdf_bytes: Vec::new(),
            }),
            rendered: Arc::default(),
        }
    }
}

impl FakeSam {
    #[must_use]
    pub fn authorizing(
        self,
        authorization: Result<AuthorizationResult, AuthorizationError>,
    ) -> Self {
        Self {
            authorization,
            ..self
        }
    }

    #[must_use]
    pub fn with_a_stored_credential(self) -> Self {
        Self {
            stored_credential: Some(Credential::new(
                Email::new("someone@example.com".to_owned()),
                Password::new("hunter2".to_owned()),
            )),
            ..self
        }
    }

    #[must_use]
    pub fn failing_to_clear(self, details: &str) -> Self {
        Self {
            clear_failure: Some(details.to_owned()),
            ..self
        }
    }

    #[must_use]
    pub fn failing_to_save(self, details: &str) -> Self {
        Self {
            save_failure: Some(details.to_owned()),
            ..self
        }
    }

    #[must_use]
    pub fn listing(self, students: Result<Vec<Student>, StudentGatewayError>) -> Self {
        Self { students, ..self }
    }

    #[must_use]
    pub fn profiling(
        self,
        musician_profile: Result<MusicianProfile, MusicianProfileGatewayError>,
    ) -> Self {
        Self {
            musician_profile,
            ..self
        }
    }

    #[must_use]
    pub fn teaching(self, lessons: Result<StudentLessons, StudentLessonsGatewayError>) -> Self {
        Self { lessons, ..self }
    }

    #[must_use]
    pub fn rendering(
        self,
        rendering: Result<EvaluationFormDocument, EvaluationFormGatewayError>,
    ) -> Self {
        Self { rendering, ..self }
    }

    #[must_use]
    pub fn recording_renders_in(self, rendered: Arc<Mutex<Option<EvaluationFormDetails>>>) -> Self {
        Self { rendered, ..self }
    }

    #[must_use]
    pub fn build(self) -> ApplicationFacade {
        let authorizer: Arc<dyn AuthorizeCredentialGateway> =
            Arc::new(Answering(self.authorization));
        let credential_store = Arc::new(FakeCredentialStore {
            stored: Mutex::new(self.stored_credential),
            clear_failure: self.clear_failure,
            save_failure: self.save_failure,
        });
        let lessons: Arc<dyn StudentLessonsGateway> = Arc::new(Answering(self.lessons));
        let students: Arc<dyn StudentGateway> = Arc::new(Answering(self.students));

        ApplicationFacade::new(UseCases {
            login_and_remember_credentials: LoginAndRememberCredentialsUseCase::new(
                authorizer.clone(),
                credential_store.clone(),
            ),
            restore_session: RestoreSessionUseCase::new(
                credential_store.clone(),
                credential_store.clone(),
                authorizer,
            ),
            logout: LogoutUseCase::new(credential_store),
            retrieve_all_available_students: RetrieveAllAvailableStudentsUseCase::new(
                students.clone(),
            ),
            retrieve_student_lessons: RetrieveStudentLessonsUseCase::new(lessons.clone()),
            assess_student_progress: AssessStudentProgressUseCase::new(
                Arc::new(Answering(self.musician_profile)),
                lessons.clone(),
            ),
            generate_evaluation_form: GenerateEvaluationFormUseCase::new(
                students.clone(),
                Arc::new(RecordingRenderer {
                    result: self.rendering,
                    rendered: self.rendered,
                }),
            ),
            suggest_evaluation_defaults: SuggestEvaluationDefaultsUseCase::new(students, lessons),
        })
    }
}

struct Answering<T>(T);

impl AuthorizeCredentialGateway for Answering<Result<AuthorizationResult, AuthorizationError>> {
    fn authorize(&self, _: &Credential) -> Result<AuthorizationResult, AuthorizationError> {
        self.0.clone()
    }
}

impl StudentGateway for Answering<Result<Vec<Student>, StudentGatewayError>> {
    fn get_available_records(&self) -> Result<Vec<Student>, StudentGatewayError> {
        self.0.clone()
    }
}

impl MusicianProfileGateway for Answering<Result<MusicianProfile, MusicianProfileGatewayError>> {
    fn get_by_id(&self, _id: &StudentId) -> Result<MusicianProfile, MusicianProfileGatewayError> {
        self.0.clone()
    }
}

impl StudentLessonsGateway for Answering<Result<StudentLessons, StudentLessonsGatewayError>> {
    fn get_all_for_student_with_id(
        &self,
        _id: &StudentId,
    ) -> Result<StudentLessons, StudentLessonsGatewayError> {
        self.0.clone()
    }
}

struct RecordingRenderer {
    result: Result<EvaluationFormDocument, EvaluationFormGatewayError>,
    rendered: Arc<Mutex<Option<EvaluationFormDetails>>>,
}

impl EvaluationFormGateway for RecordingRenderer {
    fn render(
        &self,
        details: &EvaluationFormDetails,
    ) -> Result<EvaluationFormDocument, EvaluationFormGatewayError> {
        *self.rendered.lock().unwrap_or_else(PoisonError::into_inner) = Some(details.clone());
        self.result.clone()
    }
}

struct FakeCredentialStore {
    stored: Mutex<Option<Credential>>,
    clear_failure: Option<String>,
    save_failure: Option<String>,
}

impl FakeCredentialStore {
    fn stored(&self) -> MutexGuard<'_, Option<Credential>> {
        self.stored.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl SaveCredentialGateway for FakeCredentialStore {
    fn save(&self, credential: &Credential) -> Result<(), SaveCredentialGatewayError> {
        if let Some(details) = &self.save_failure {
            return Err(SaveCredentialGatewayError::UnableToPerformOperation {
                details: details.clone(),
            });
        }
        *self.stored() = Some(credential.clone());
        Ok(())
    }
}

impl LoadCredentialGateway for FakeCredentialStore {
    fn load(&self) -> Option<Credential> {
        self.stored().clone()
    }
}

impl ClearCredentialGateway for FakeCredentialStore {
    fn clear(&self) -> Result<(), ClearCredentialGatewayError> {
        if let Some(details) = &self.clear_failure {
            return Err(ClearCredentialGatewayError::UnableToPerformOperation {
                details: details.clone(),
            });
        }
        *self.stored() = None;
        Ok(())
    }
}

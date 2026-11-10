use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use authentication::application::gateways::AuthorizeCredentialGateway;
use authentication::application::use_cases::{
    LoginAndRememberCredentialsUseCase, LogoutUseCase, RestoreSessionUseCase,
};
use encrypted_file_store::FileCredentialStore;
use evaluation_form_pdf::EvaluationFormGatewayPdfImpl;
use sam_portal::{
    authentication::adapters::gateways::AuthorizationGatewaySamImpl,
    lessons::adapters::gateways::{MusicianProfileGatewaySamImpl, StudentLessonsGatewaySamImpl},
    portal::{
        client::{CacheTtl, SamClient, SamClientCacheDecorator, SamClientImpl, SystemClock},
        http::SamOperations,
    },
    roster::adapters::gateways::StudentGatewaySamImpl,
};
use student::application::gateways::{
    MusicianProfileGateway, StudentGateway, StudentLessonsGateway,
};
use student::application::use_cases::{
    AssessStudentProgressUseCase, GenerateEvaluationFormUseCase,
    RetrieveAllAvailableStudentsUseCase, RetrieveStudentLessonsUseCase,
    SuggestEvaluationDefaultsUseCase,
};

use crate::api::ApplicationFacade;

pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(120);
const STUDENTS_CACHE_TTL: Duration = Duration::from_secs(300);
const LESSONS_CACHE_TTL: Duration = Duration::from_secs(60);

pub fn build_application(
    config: &Config,
    data_directory: &Path,
) -> Result<ApplicationFacade, StartupError> {
    build_application_with(config, data_directory, http_client_builder(REQUEST_TIMEOUT))
}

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

pub struct Config {
    pub base_url: String,
    pub auth_endpoint: String,
    pub dashboard_endpoint: String,
    pub students_listing_endpoint: String,
    pub student_lessons_endpoint: String,
}

impl Config {
    #[must_use]
    pub fn production() -> Self {
        Self {
            base_url: "https://musical.congregacao.org.br".to_owned(),
            auth_endpoint: "autenticar".to_owned(),
            dashboard_endpoint: "painel".to_owned(),
            students_listing_endpoint: "alunos/listagem".to_owned(),
            student_lessons_endpoint: "licoes/index".to_owned(),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum StartupError {
    #[error("Unable to build the HTTP client")]
    HttpClient(#[source] reqwest::Error),
}

pub fn build_application_with(
    config: &Config,
    data_directory: &Path,
    http_client_builder: reqwest::blocking::ClientBuilder,
) -> Result<ApplicationFacade, StartupError> {
    let credential_store: Arc<FileCredentialStore> =
        Arc::new(FileCredentialStore::under(data_directory));
    let sam_client: Arc<dyn SamClient> = build_sam_client(config, http_client_builder)?;

    let authentication: AuthenticationUseCases =
        authentication_use_cases(credential_store, sam_client.clone());
    let student: StudentUseCases = student_use_cases(sam_client);

    Ok(ApplicationFacade::new(UseCases {
        login_and_remember_credentials: authentication.login_and_remember_credentials,
        restore_session: authentication.restore_session,
        logout: authentication.logout,
        retrieve_all_available_students: student.retrieve_all_available_students,
        retrieve_student_lessons: student.retrieve_student_lessons,
        assess_student_progress: student.assess_student_progress,
        generate_evaluation_form: student.generate_evaluation_form,
        suggest_evaluation_defaults: student.suggest_evaluation_defaults,
    }))
}

fn build_sam_client(
    config: &Config,
    http_client_builder: reqwest::blocking::ClientBuilder,
) -> Result<Arc<dyn SamClient>, StartupError> {
    let reqwest_client: reqwest::blocking::Client = http_client_builder
        .build()
        .map_err(StartupError::HttpClient)?;

    let sam_operations: SamOperations = SamOperations::new(
        reqwest_client,
        &config.base_url,
        &config.auth_endpoint,
        &config.dashboard_endpoint,
        &config.students_listing_endpoint,
        &config.student_lessons_endpoint,
    );

    Ok(Arc::new(SamClientCacheDecorator::new(
        Arc::new(SamClientImpl::new(sam_operations)),
        Arc::new(SystemClock),
        CacheTtl {
            students: STUDENTS_CACHE_TTL,
            lessons: LESSONS_CACHE_TTL,
        },
    )))
}

fn authentication_use_cases(
    credential_store: Arc<FileCredentialStore>,
    sam_client: Arc<dyn SamClient>,
) -> AuthenticationUseCases {
    let authorization: Arc<dyn AuthorizeCredentialGateway> =
        Arc::new(AuthorizationGatewaySamImpl::new(sam_client));

    AuthenticationUseCases {
        login_and_remember_credentials: LoginAndRememberCredentialsUseCase::new(
            authorization.clone(),
            credential_store.clone(),
        ),
        logout: LogoutUseCase::new(credential_store.clone()),
        restore_session: RestoreSessionUseCase::new(
            credential_store.clone(),
            credential_store,
            authorization,
        ),
    }
}

fn student_use_cases(sam_client: Arc<dyn SamClient>) -> StudentUseCases {
    let students: Arc<dyn StudentGateway> =
        Arc::new(StudentGatewaySamImpl::new(sam_client.clone()));
    let lessons: Arc<dyn StudentLessonsGateway> =
        Arc::new(StudentLessonsGatewaySamImpl::new(sam_client.clone()));
    let profiles: Arc<dyn MusicianProfileGateway> =
        Arc::new(MusicianProfileGatewaySamImpl::new(sam_client));

    StudentUseCases {
        retrieve_all_available_students: RetrieveAllAvailableStudentsUseCase::new(students.clone()),
        retrieve_student_lessons: RetrieveStudentLessonsUseCase::new(lessons.clone()),
        assess_student_progress: AssessStudentProgressUseCase::new(profiles, lessons.clone()),
        generate_evaluation_form: GenerateEvaluationFormUseCase::new(
            students.clone(),
            Arc::new(EvaluationFormGatewayPdfImpl::bundled()),
        ),
        suggest_evaluation_defaults: SuggestEvaluationDefaultsUseCase::new(students, lessons),
    }
}

struct AuthenticationUseCases {
    login_and_remember_credentials: LoginAndRememberCredentialsUseCase,
    restore_session: RestoreSessionUseCase,
    logout: LogoutUseCase,
}

struct StudentUseCases {
    retrieve_all_available_students: RetrieveAllAvailableStudentsUseCase,
    retrieve_student_lessons: RetrieveStudentLessonsUseCase,
    assess_student_progress: AssessStudentProgressUseCase,
    generate_evaluation_form: GenerateEvaluationFormUseCase,
    suggest_evaluation_defaults: SuggestEvaluationDefaultsUseCase,
}

pub fn http_client_builder(timeout: Duration) -> reqwest::blocking::ClientBuilder {
    let builder: reqwest::blocking::ClientBuilder = reqwest::blocking::Client::builder()
        .timeout(timeout)
        .redirect(reqwest::redirect::Policy::none())
        .cookie_store(true);
    trusting_platform_roots(builder)
}

#[cfg(not(target_os = "android"))]
const fn trusting_platform_roots(
    builder: reqwest::blocking::ClientBuilder,
) -> reqwest::blocking::ClientBuilder {
    builder
}

// The platform verifier needs a JNI initialisation on Android, and without it the first
// TLS handshake panics reqwest's event loop thread, so Android trusts Mozilla's bundled
// roots instead. `from_der` cannot fail with the rustls backend, it only copies the bytes.
#[cfg(target_os = "android")]
fn trusting_platform_roots(
    builder: reqwest::blocking::ClientBuilder,
) -> reqwest::blocking::ClientBuilder {
    builder.tls_certs_only(
        webpki_root_certs::TLS_SERVER_ROOT_CERTS
            .iter()
            .filter_map(|root| reqwest::Certificate::from_der(root).ok()),
    )
}

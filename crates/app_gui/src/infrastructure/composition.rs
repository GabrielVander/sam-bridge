use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use lib_authentication::credential::AuthorizeCredentialGateway;
use lib_authentication::login::LoginAndRememberCredentialsUseCase;
use lib_authentication::logout::LogoutUseCase;
use lib_authentication::remembered_credentials::{FileCredentialStore, RestoreSessionUseCase};
use lib_sam_portal::{CachePolicy, CacheTtl, SamEndpoints, SamPortal, SamSite, SystemClock};
use lib_student::evaluation_form::{
    EvaluationFormRendererKrillaImpl, GenerateEvaluationFormUseCase,
    SuggestEvaluationDefaultsUseCase,
};
use lib_student::lessons::{
    AssessStudentProgressUseCase, MusicianProfileGateway, RetrieveStudentLessonsUseCase,
    StudentLessonsGateway,
};
use lib_student::roster::{RetrieveAllAvailableStudentsUseCase, StudentGateway};

use crate::api::{ApplicationFacade, UseCases};

pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(120);
const STUDENTS_CACHE_TTL: Duration = Duration::from_secs(300);
const LESSONS_CACHE_TTL: Duration = Duration::from_secs(60);

pub fn build_application(
    config: &Config,
    data_directory: &Path,
) -> Result<ApplicationFacade, StartupError> {
    build_application_with(config, data_directory, http_client_builder(REQUEST_TIMEOUT))
}

pub struct Config {
    pub sam_site: SamSite,
}

impl Config {
    #[must_use]
    pub fn production() -> Self {
        Self {
            sam_site: SamSite {
                base_url: "https://musical.congregacao.org.br".to_owned(),
                endpoints: SamEndpoints::portal(),
            },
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
    let sam_portal: SamPortal = build_sam_portal(config, http_client_builder)?;

    let authentication: AuthenticationUseCases =
        authentication_use_cases(credential_store, &sam_portal);
    let student: StudentUseCases = student_use_cases(&sam_portal);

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

fn build_sam_portal(
    config: &Config,
    http_client_builder: reqwest::blocking::ClientBuilder,
) -> Result<SamPortal, StartupError> {
    let http_client: reqwest::blocking::Client = http_client_builder
        .build()
        .map_err(StartupError::HttpClient)?;

    Ok(SamPortal::new(
        &config.sam_site,
        http_client,
        CachePolicy {
            ttl: CacheTtl {
                students: STUDENTS_CACHE_TTL,
                lessons: LESSONS_CACHE_TTL,
            },
            clock: Arc::new(SystemClock),
        },
    ))
}

fn authentication_use_cases(
    credential_store: Arc<FileCredentialStore>,
    sam_portal: &SamPortal,
) -> AuthenticationUseCases {
    let authorization: Arc<dyn AuthorizeCredentialGateway> = sam_portal.authorization_gateway();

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

fn student_use_cases(sam_portal: &SamPortal) -> StudentUseCases {
    let students: Arc<dyn StudentGateway> = sam_portal.student_gateway();
    let lessons: Arc<dyn StudentLessonsGateway> = sam_portal.student_lessons_gateway();
    let profiles: Arc<dyn MusicianProfileGateway> = sam_portal.musician_profile_gateway();

    StudentUseCases {
        retrieve_all_available_students: RetrieveAllAvailableStudentsUseCase::new(students.clone()),
        retrieve_student_lessons: RetrieveStudentLessonsUseCase::new(lessons.clone()),
        assess_student_progress: AssessStudentProgressUseCase::new(profiles, lessons.clone()),
        generate_evaluation_form: GenerateEvaluationFormUseCase::new(
            students.clone(),
            Arc::new(EvaluationFormRendererKrillaImpl::bundled()),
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

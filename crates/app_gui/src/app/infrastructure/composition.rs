use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use lib_authentication::{
    AuthorizeCredentialGateway, FileCredentialStore, LoginAndRememberCredentialsUseCase,
    LogoutUseCase, RestoreSessionUseCase,
};
use lib_sam_portal::{CachePolicy, CacheTtl, SamEndpoints, SamPortal, SamSite, SystemClock};
use lib_student::{
    AssessStudentProgressUseCase, RetrieveAllAvailableStudentsUseCase,
    RetrieveStudentLessonsUseCase, StudentLessonsGateway,
};
use lib_test_request::{
    DraftTestRequestUseCase, FormTemplate, RenderTestRequestUseCase, TypstTypesetter,
};

use crate::app::infrastructure::application::Application;
use crate::authentication::adapters::auth_presenter::{AuthPresenter, AuthUseCases};
use crate::lessons::adapters::lessons_presenter::{LessonsPresenter, LessonsUseCases};
use crate::roster::adapters::roster_presenter::RosterPresenter;
use crate::roster::infrastructure::file_chosen_locations::FileChosenLocations;
use crate::test_request::adapters::student_record_from_sam::StudentRecordFromSam;
use crate::test_request::adapters::test_request_presenter::{
    TestRequestPresenter, TestRequestUseCases,
};
use crate::test_request::infrastructure::system_calendar::SystemCalendar;

pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(120);
const STUDENTS_CACHE_TTL: Duration = Duration::from_secs(300);
const LESSONS_CACHE_TTL: Duration = Duration::from_secs(60);

pub fn build_application(
    config: &Config,
    data_directory: &Path,
) -> Result<Application, StartupError> {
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
) -> Result<Application, StartupError> {
    let credential_store: Arc<FileCredentialStore> =
        Arc::new(FileCredentialStore::under(data_directory));
    let sam_portal: SamPortal = build_sam_portal(config, http_client_builder)?;

    Ok(Application::new(
        auth_presenter(credential_store, &sam_portal),
        roster_presenter(data_directory, &sam_portal),
        lessons_presenter(&sam_portal),
        test_request_presenter(&sam_portal),
    ))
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

fn auth_presenter(
    credential_store: Arc<FileCredentialStore>,
    sam_portal: &SamPortal,
) -> AuthPresenter {
    let authorization: Arc<dyn AuthorizeCredentialGateway> = sam_portal.authorization_gateway();

    AuthPresenter::new(AuthUseCases {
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
    })
}

fn roster_presenter(data_directory: &Path, sam_portal: &SamPortal) -> RosterPresenter {
    RosterPresenter::new(
        RetrieveAllAvailableStudentsUseCase::new(sam_portal.student_gateway()),
        Arc::new(FileChosenLocations::under(data_directory)),
    )
}

fn lessons_presenter(sam_portal: &SamPortal) -> LessonsPresenter {
    let lessons: Arc<dyn StudentLessonsGateway> = sam_portal.student_lessons_gateway();

    LessonsPresenter::new(LessonsUseCases {
        retrieve_student_lessons: RetrieveStudentLessonsUseCase::new(lessons.clone()),
        assess_student_progress: AssessStudentProgressUseCase::new(
            sam_portal.musician_profile_gateway(),
            lessons,
        ),
    })
}

fn test_request_presenter(sam_portal: &SamPortal) -> TestRequestPresenter {
    let records = StudentRecordFromSam::new(
        sam_portal.student_gateway(),
        sam_portal.student_lessons_gateway(),
    );

    TestRequestPresenter::new(TestRequestUseCases {
        draft_test_request: DraftTestRequestUseCase::new(
            Arc::new(records),
            Arc::new(SystemCalendar),
        ),
        render_test_request: RenderTestRequestUseCase::new(Arc::new(TypstTypesetter::new(
            FormTemplate::test_request(),
        ))),
    })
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

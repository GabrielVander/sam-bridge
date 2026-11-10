use thiserror::Error;

#[derive(Debug, Clone)]
pub struct SamOperations {
    client: reqwest::blocking::Client,
    authentication_url: String,
    dashboard_url: String,
    students_listing_url: String,
    student_lessons_base_url: String,
}

impl SamOperations {
    #[must_use]
    pub fn new(
        client: reqwest::blocking::Client,
        base_url: &str,
        endpoints: &SamEndpoints,
    ) -> Self {
        Self {
            client,
            authentication_url: Self::join(base_url, &endpoints.authentication),
            dashboard_url: Self::join(base_url, &endpoints.dashboard),
            students_listing_url: Self::join(base_url, &endpoints.students_listing),
            student_lessons_base_url: Self::join(base_url, &endpoints.student_lessons),
        }
    }

    fn join(base_url: &str, endpoint: &str) -> String {
        format!(
            "{}/{}",
            base_url.trim_end_matches('/'),
            endpoint.trim_start_matches('/')
        )
    }

    pub(crate) fn authenticate(
        &self,
        login: &str,
        password: &str,
    ) -> Result<SamResponse, SamOperationError> {
        Self::execute(
            self.client
                .post(self.authentication_url.clone())
                .form(&[("login", login), ("password", password)]),
            "authentication",
        )
    }

    pub(crate) fn dashboard(&self) -> Result<SamResponse, SamOperationError> {
        Self::execute(self.client.get(self.dashboard_url.clone()), "dashboard")
    }

    pub(crate) fn students_listing(&self) -> Result<SamResponse, SamOperationError> {
        Self::execute(
            self.client.get(self.students_listing_url.clone()),
            "students_listing",
        )
    }

    pub(crate) fn student_lessons(
        &self,
        student_id: &str,
    ) -> Result<SamResponse, SamOperationError> {
        Self::execute(
            self.client
                .get(format!("{}/{student_id}", self.student_lessons_base_url)),
            "student_lessons",
        )
    }

    fn execute(
        request: reqwest::blocking::RequestBuilder,
        operation: &str,
    ) -> Result<SamResponse, SamOperationError> {
        request
            .send()
            .map_err(|source| SamOperationError::RequestError {
                source,
                operation: operation.to_string(),
            })
            .and_then(|response| {
                SamResponse::from_reqwest_response(response).map_err(|source| {
                    SamOperationError::DecodeError {
                        source,
                        operation: operation.to_string(),
                    }
                })
            })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SamEndpoints {
    pub authentication: String,
    pub dashboard: String,
    pub students_listing: String,
    pub student_lessons: String,
}

impl SamEndpoints {
    #[must_use]
    pub fn portal() -> Self {
        Self {
            authentication: "autenticar".to_owned(),
            dashboard: "painel".to_owned(),
            students_listing: "alunos/listagem".to_owned(),
            student_lessons: "licoes/index".to_owned(),
        }
    }
}

pub struct SamResponse {
    pub status: u16,
    pub body: String,
}

impl SamResponse {
    fn from_reqwest_response(
        response: reqwest::blocking::Response,
    ) -> Result<Self, reqwest::Error> {
        Ok(Self {
            status: response.status().as_u16(),
            body: response.text()?,
        })
    }
}

#[derive(Error, Debug)]
pub enum SamOperationError {
    #[error("Request failed for operation '{operation}'")]
    RequestError {
        source: reqwest::Error,
        operation: String,
    },
    #[error("Unable to decode response for operation '{operation}'")]
    DecodeError {
        source: reqwest::Error,
        operation: String,
    },
}

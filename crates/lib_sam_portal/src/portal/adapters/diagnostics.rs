use std::error::Error;

use lib_student::gateway_failure::FailureKind;

use crate::portal::adapters::sam_client::SamClientError;

const MAX_CHARS: usize = 500;
const KEPT_CHARS_WHEN_TRUNCATED: usize = 499;

#[must_use]
pub fn error_chain(error: &dyn Error) -> String {
    let mut rendered: String = error.to_string();
    let mut current: Option<&(dyn Error + 'static)> = error.source();

    while let Some(cause) = current {
        rendered.push_str(": ");
        rendered.push_str(&cause.to_string());
        current = cause.source();
    }

    truncate(rendered)
}

fn truncate(text: String) -> String {
    if text.chars().count() <= MAX_CHARS {
        return text;
    }

    let mut truncated: String = text.chars().take(KEPT_CHARS_WHEN_TRUNCATED).collect();
    truncated.push('…');
    truncated
}

impl From<&SamClientError> for FailureKind {
    fn from(error: &SamClientError) -> Self {
        match error {
            SamClientError::RequestError { .. } => Self::Transient,
            SamClientError::UnexpectedResponse { .. } => Self::Unexpected,
            SamClientError::SessionExpired => Self::SessionExpired,
        }
    }
}

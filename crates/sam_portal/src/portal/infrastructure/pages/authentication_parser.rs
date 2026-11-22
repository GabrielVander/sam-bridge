use reqwest::StatusCode;

use crate::portal::infrastructure::sam_operations::SamResponse;

const INVALID_CREDENTIALS_MARKER: &str = "<p>* Oops... O usuário ou senha incorretos!</p>";

pub fn parse_authentication_response(response: &SamResponse) -> AuthResponse {
    if response.status == StatusCode::OK.as_u16()
        && response.body.contains(INVALID_CREDENTIALS_MARKER)
    {
        return AuthResponse::InvalidCredentials;
    }

    if response.status == StatusCode::SEE_OTHER.as_u16() {
        return AuthResponse::Authenticated;
    }

    AuthResponse::Unexpected
}

#[derive(Debug, PartialEq, Eq)]
pub enum AuthResponse {
    Authenticated,
    InvalidCredentials,
    Unexpected,
}

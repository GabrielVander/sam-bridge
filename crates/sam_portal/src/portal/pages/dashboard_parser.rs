use reqwest::StatusCode;

use crate::portal::http::SamResponse;

pub const fn parse_dashboard_response(response: &SamResponse) -> DashboardResponse {
    if response.status != StatusCode::OK.as_u16() {
        return DashboardResponse::Unauthenticated;
    }

    DashboardResponse::Accessed
}

pub enum DashboardResponse {
    Accessed,
    Unauthenticated,
}

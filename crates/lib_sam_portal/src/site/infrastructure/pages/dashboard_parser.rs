use reqwest::StatusCode;

use crate::site::infrastructure::sam_operations::SamResponse;

pub fn parse_dashboard_response(response: &SamResponse) -> DashboardResponse {
    if response.status != StatusCode::OK {
        return DashboardResponse::Unauthenticated;
    }

    DashboardResponse::Accessed
}

pub enum DashboardResponse {
    Accessed,
    Unauthenticated,
}

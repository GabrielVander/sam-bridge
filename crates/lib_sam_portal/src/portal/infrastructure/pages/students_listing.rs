use reqwest::StatusCode;

use crate::portal::adapters::sam_pages::SamStudent;
use crate::portal::infrastructure::pages::PageError;

pub fn parse_students_listing(
    response_status: StatusCode,
    body: &str,
) -> Result<Vec<SamStudent>, PageError> {
    if response_status != StatusCode::OK {
        return Err(PageError::UnexpectedStatus {
            page: "student listing",
            status: response_status,
        });
    }

    let response: SamStudentsJsonResponse =
        serde_json::from_str(body).map_err(PageError::MalformedStudentListing)?;

    Ok(response.data.iter().map(SamStudent::from).collect())
}

#[derive(serde::Deserialize, Debug)]
struct SamStudentsJsonResponse {
    data: Vec<SamSingleStudentJsonResponse>,
}

type SamSingleStudentJsonResponse = Vec<String>;

impl From<&SamSingleStudentJsonResponse> for SamStudent {
    fn from(value: &SamSingleStudentJsonResponse) -> Self {
        Self {
            id: column(value, 0),
            name: column(value, 1),
            location: column(value, 2),
            role: column(value, 3),
            instrument: column(value, 4),
            level: column(value, 5),
        }
    }
}

fn column(row: &SamSingleStudentJsonResponse, index: usize) -> String {
    row.get(index).cloned().unwrap_or_default()
}

// FRB only scans `api/`, so the Main entry that Dart calls at startup has to live here.

use std::path::PathBuf;

use sam_portal::portal::diagnostics::error_chain;

use crate::api::ApplicationFacade;
use crate::api::error_report::{ErrorKindDto, ErrorReportDto};
use crate::infrastructure::composition::{self, Config, StartupError};

pub fn build_main_application(data_directory: String) -> Result<ApplicationFacade, ErrorReportDto> {
    composition::build_application(&Config::production(), &PathBuf::from(data_directory))
        .map_err(ErrorReportDto::from)
}

impl From<StartupError> for ErrorReportDto {
    fn from(error: StartupError) -> Self {
        let kind: ErrorKindDto = match error {
            StartupError::HttpClient(_) => ErrorKindDto::Unknown,
        };

        Self {
            kind,
            details: error_chain(&error),
        }
    }
}

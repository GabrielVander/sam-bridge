use std::path::PathBuf;

use lib_sam_portal::error_chain;

use crate::app::infrastructure::application::Application;
use crate::app::infrastructure::composition::{self, Config, StartupError};
use crate::errors::adapters::error_report::{ErrorKindDto, ErrorReportDto};

pub fn build_main_application(data_directory: String) -> Result<Application, ErrorReportDto> {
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

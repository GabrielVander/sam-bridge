use student::application::use_cases::EvaluationFormError;
use student::domain::entities::EvaluationFormDocument;

use crate::api::error_report::ErrorReportDto;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GenerateEvaluationFormOutcomeDto {
    Success {
        file_name: String,
        pdf_bytes: Vec<u8>,
    },
    Failure {
        report: ErrorReportDto,
    },
}

impl From<Result<EvaluationFormDocument, EvaluationFormError>>
    for GenerateEvaluationFormOutcomeDto
{
    fn from(result: Result<EvaluationFormDocument, EvaluationFormError>) -> Self {
        match result {
            Ok(document) => Self::Success {
                file_name: document.file_name,
                pdf_bytes: document.pdf_bytes,
            },
            Err(error) => Self::Failure {
                report: error.into(),
            },
        }
    }
}

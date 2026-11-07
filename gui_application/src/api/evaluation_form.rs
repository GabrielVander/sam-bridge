use chrono::NaiveDate;
use student::application::use_cases::EvaluationFormError;
use student::domain::entities::{Evaluation, EvaluationFormDocument, TestType};

use crate::api::error_report::ErrorReportDto;
use crate::api::lessons::DateDto;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SuggestEvaluationDefaultsOutcomeDto {
    Success { test_type: Option<TestTypeDto> },
    Failure { report: ErrorReportDto },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestTypeDto {
    YouthService,
    OfficialService,
    Officialization,
    Exchange,
    Return,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvaluationDto {
    Test {
        test_type: TestTypeDto,
        practical_only: bool,
    },
    MsaConclusion,
}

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

impl From<Result<Option<TestType>, EvaluationFormError>> for SuggestEvaluationDefaultsOutcomeDto {
    fn from(result: Result<Option<TestType>, EvaluationFormError>) -> Self {
        match result {
            Ok(test_type) => Self::Success {
                test_type: test_type.map(TestTypeDto::from),
            },
            Err(error) => Self::Failure {
                report: error.into(),
            },
        }
    }
}

impl From<TestType> for TestTypeDto {
    fn from(test_type: TestType) -> Self {
        match test_type {
            TestType::YouthService => Self::YouthService,
            TestType::OfficialService => Self::OfficialService,
            TestType::Officialization => Self::Officialization,
            TestType::Exchange => Self::Exchange,
            TestType::Return => Self::Return,
        }
    }
}

impl From<TestTypeDto> for TestType {
    fn from(test_type: TestTypeDto) -> Self {
        match test_type {
            TestTypeDto::YouthService => Self::YouthService,
            TestTypeDto::OfficialService => Self::OfficialService,
            TestTypeDto::Officialization => Self::Officialization,
            TestTypeDto::Exchange => Self::Exchange,
            TestTypeDto::Return => Self::Return,
        }
    }
}

impl From<EvaluationDto> for Evaluation {
    fn from(evaluation: EvaluationDto) -> Self {
        match evaluation {
            EvaluationDto::Test {
                test_type,
                practical_only,
            } => Self::Test {
                test_type: test_type.into(),
                practical_only,
            },
            EvaluationDto::MsaConclusion => Self::MsaConclusion,
        }
    }
}

impl TryFrom<DateDto> for NaiveDate {
    type Error = EvaluationFormError;

    fn try_from(date: DateDto) -> Result<Self, Self::Error> {
        Self::from_ymd_opt(date.year, date.month, date.day)
            .ok_or(EvaluationFormError::InvalidTestDate)
    }
}

use lib_test_request::{RequestKind, TestRequest};

use crate::errors::adapters::error_report::ErrorReportDto;
use crate::lessons::adapters::lessons_state::DateDto;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TestRequestState {
    Idle,
    Drafting,
    Editing {
        request: TestRequestDto,
        pdf: Vec<u8>,
        preview: Vec<u8>,
    },
    Failure {
        report: ErrorReportDto,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestRequestDto {
    pub date: DateDto,
    pub locality: String,
    pub student: String,
    pub congregation: String,
    pub instrument: String,
    pub method: String,
    pub kind: Option<RequestKindDto>,
    pub changed_from: String,
    pub changed_to: String,
}

impl From<TestRequest> for TestRequestDto {
    fn from(request: TestRequest) -> Self {
        let (changed_from, changed_to) = match &request.kind {
            Some(RequestKind::InstrumentChange { from, to }) => (from.clone(), to.clone()),
            _ => (String::new(), String::new()),
        };

        Self {
            date: request.date.into(),
            locality: request.locality,
            student: request.student,
            congregation: request.congregation,
            instrument: request.instrument,
            method: request.method,
            kind: request.kind.as_ref().map(RequestKindDto::from),
            changed_from,
            changed_to,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestKindDto {
    YouthMeeting,
    OfficialService,
    InstrumentChange,
}

impl From<&RequestKind> for RequestKindDto {
    fn from(kind: &RequestKind) -> Self {
        match kind {
            RequestKind::YouthMeeting => Self::YouthMeeting,
            RequestKind::OfficialService => Self::OfficialService,
            RequestKind::InstrumentChange { .. } => Self::InstrumentChange,
        }
    }
}

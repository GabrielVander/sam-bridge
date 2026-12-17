use chrono::NaiveDate;
use lib_test_request::{RequestKind, TestRequest};

use crate::errors::adapters::error_report::ErrorReportDto;
use crate::lessons::adapters::lessons_state::DateDto;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TestRequestState {
    Idle,
    Drafting,
    Editing {
        request: Box<TestRequestDto>,
        pdf: Vec<u8>,
        preview: Vec<u8>,
        file_name: String,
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

impl TryFrom<TestRequestDto> for TestRequest {
    type Error = ImpossibleDate;

    fn try_from(request: TestRequestDto) -> Result<Self, Self::Error> {
        let kind = request.kind.map(|kind| match kind {
            RequestKindDto::YouthMeeting => RequestKind::YouthMeeting,
            RequestKindDto::OfficialService => RequestKind::OfficialService,
            RequestKindDto::InstrumentChange => RequestKind::InstrumentChange {
                from: request.changed_from.clone(),
                to: request.changed_to.clone(),
            },
        });

        Ok(Self {
            date: date_of(request.date)?,
            locality: request.locality,
            student: request.student,
            congregation: request.congregation,
            instrument: request.instrument,
            method: request.method,
            kind,
        })
    }
}

fn date_of(date: DateDto) -> Result<NaiveDate, ImpossibleDate> {
    NaiveDate::from_ymd_opt(date.year, date.month, date.day).ok_or(ImpossibleDate { date })
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("There is no day {}/{}/{}", date.day, date.month, date.year)]
pub struct ImpossibleDate {
    pub date: DateDto,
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

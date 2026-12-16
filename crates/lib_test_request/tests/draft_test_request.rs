#![allow(clippy::expect_used)]

use std::sync::Arc;

use chrono::NaiveDate;
use lib_test_request::{
    Calendar, DraftTestRequestUseCase, MusicianStage, RequestKind, StudentId, StudentRecord,
    StudentRecordGateway, StudentRecordGatewayError, TestRequest,
};
use pretty_assertions::assert_eq;

#[test]
fn a_student_preparing_for_the_youth_meeting_is_drafted_for_a_youth_meeting_test() {
    let request = draft_for(record_at(MusicianStage::PreparingForYouthMeeting));

    assert_eq!(
        request.map(|request| request.kind),
        Ok(Some(RequestKind::YouthMeeting))
    );
}

#[test]
fn the_request_is_dated_the_day_it_is_drafted() {
    let request = draft_for(record_at(MusicianStage::Unknown));

    assert_eq!(request.map(|request| request.date), Ok(today()));
}

fn draft_for(record: StudentRecord) -> Result<TestRequest, StudentRecordGatewayError> {
    DraftTestRequestUseCase::new(
        Arc::new(FakeSam(Ok(record))),
        Arc::new(FixedCalendar(today())),
    )
    .execute(&StudentId::new("42".to_owned()))
}

const fn record_at(stage: MusicianStage) -> StudentRecord {
    StudentRecord {
        name: String::new(),
        congregation: String::new(),
        stage,
        instrument: None,
        method: None,
    }
}

const fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 16).expect("a valid date")
}

struct FakeSam(Result<StudentRecord, StudentRecordGatewayError>);

impl StudentRecordGateway for FakeSam {
    fn record_of(&self, _student: &StudentId) -> Result<StudentRecord, StudentRecordGatewayError> {
        self.0.clone()
    }
}

struct FixedCalendar(NaiveDate);

impl Calendar for FixedCalendar {
    fn today(&self) -> NaiveDate {
        self.0
    }
}

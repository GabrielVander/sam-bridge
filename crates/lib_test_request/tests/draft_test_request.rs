#![allow(clippy::expect_used)]

use std::sync::Arc;

use chrono::NaiveDate;
use lib_test_request::{
    CalendarGateway, DraftTestRequestUseCase, MusicianStage, RequestKind, StudentId, StudentRecord,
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
fn a_musician_playing_in_the_youth_meeting_is_drafted_for_an_official_service_test() {
    let request = draft_for(record_at(MusicianStage::PlaysInYouthMeeting));

    assert_eq!(
        request.map(|request| request.kind),
        Ok(Some(RequestKind::OfficialService))
    );
}

#[test]
fn a_musician_playing_in_the_official_service_is_drafted_for_a_change_from_their_instrument() {
    let record = StudentRecord {
        instrument: Some("Violino".to_owned()),
        ..record_at(MusicianStage::PlaysInOfficialService)
    };

    let request = draft_for(record);

    assert_eq!(
        request.map(|request| request.kind),
        Ok(Some(RequestKind::InstrumentChange {
            from: "Violino".to_owned(),
            to: String::new(),
        }))
    );
}

#[test]
fn a_musician_at_an_unknown_stage_is_drafted_without_a_request_kind() {
    let request = draft_for(record_at(MusicianStage::Unknown));

    assert_eq!(request.map(|request| request.kind), Ok(None));
}

#[test]
fn the_student_is_identified_as_in_their_record() {
    let record = StudentRecord {
        name: "Maria Silva".to_owned(),
        congregation: "Jardim Esperança".to_owned(),
        instrument: Some("Violino".to_owned()),
        method: Some("Laoureux 1".to_owned()),
        ..record_at(MusicianStage::Unknown)
    };

    let request = draft_for(record).expect("drafted");

    assert_eq!(
        (
            request.student.as_str(),
            request.congregation.as_str(),
            request.instrument.as_str(),
            request.method.as_str()
        ),
        ("Maria Silva", "Jardim Esperança", "Violino", "Laoureux 1")
    );
}

#[test]
fn a_musician_without_an_instrument_is_drafted_with_it_blank() {
    let request = draft_for(record_at(MusicianStage::PlaysInOfficialService)).expect("drafted");

    assert_eq!(
        (request.instrument.as_str(), request.kind),
        (
            "",
            Some(RequestKind::InstrumentChange {
                from: String::new(),
                to: String::new(),
            })
        )
    );
}

#[test]
fn a_failure_to_retrieve_the_record_keeps_its_reason() {
    let expired = StudentRecordGatewayError::SessionExpired {
        details: "login page".to_owned(),
    };

    let request = draft_from(Err(expired.clone()));

    assert_eq!(request, Err(expired));
}

#[test]
fn the_request_is_dated_the_day_it_is_drafted() {
    let request = draft_for(record_at(MusicianStage::Unknown));

    assert_eq!(request.map(|request| request.date), Ok(today()));
}

fn draft_for(record: StudentRecord) -> Result<TestRequest, StudentRecordGatewayError> {
    draft_from(Ok(record))
}

fn draft_from(
    answer: Result<StudentRecord, StudentRecordGatewayError>,
) -> Result<TestRequest, StudentRecordGatewayError> {
    DraftTestRequestUseCase::new(Arc::new(FakeSam(answer)), Arc::new(FixedCalendar(today())))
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

impl CalendarGateway for FixedCalendar {
    fn today(&self) -> NaiveDate {
        self.0
    }
}

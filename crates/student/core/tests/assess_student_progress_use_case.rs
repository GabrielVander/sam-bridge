use std::sync::Arc;

use pretty_assertions::assert_eq;
use student::application::gateways::{
    FailureKind, MusicianProfileGatewayError, StudentLessonsGatewayError,
};
use student::application::use_cases::{AssessStudentProgressError, AssessStudentProgressUseCase};
use student::domain::entities::{
    AssessError, Checkpoint, CheckpointStatus, Instrument, MethodBook, MusicianLevel,
    MusicianProfile, ProgressAssessment, ProgressionLevel, StudentId, StudentLessons,
};

#[path = "support/helpers.rs"]
mod support;
use support::{
    FakeMusicianProfileGateway, FakeStudentLessonsGateway, checkpoint, method_lesson_in, msa_lesson,
};

#[test]
fn assesses_progress_from_the_gateways_profile_and_lessons() {
    let result: Result<ProgressAssessment, AssessStudentProgressError> = assessment_given(
        Ok(musician(MusicianLevel::Candidate, Some(Instrument::Violin))),
        Ok(StudentLessons {
            msa: vec![msa_lesson("12", "12")],
            method: vec![method_lesson_in(MethodBook::Laoureux1, "35", "0")],
        }),
    );

    let assessment: ProgressAssessment = result.expect("should succeed");

    let youth_service: &Checkpoint =
        checkpoint(&assessment, ProgressionLevel::YouthService).expect("youth service checkpoint");

    assert_eq!(youth_service.status, CheckpointStatus::ReadyForExam);
}

#[test]
fn propagates_profile_gateway_errors() {
    let result: Result<ProgressAssessment, AssessStudentProgressError> = assessment_given(
        Err(MusicianProfileGatewayError::NotFound),
        Ok(StudentLessons::default()),
    );

    assert_eq!(
        result,
        Err(AssessStudentProgressError::Profile(
            MusicianProfileGatewayError::NotFound
        ))
    );
}

#[test]
fn propagates_profile_gateway_failures_with_their_kind_and_details() {
    let failure: MusicianProfileGatewayError =
        MusicianProfileGatewayError::UnableToPerformOperation {
            kind: FailureKind::SessionExpired,
            details: "Session expired".to_owned(),
        };

    let result: Result<ProgressAssessment, AssessStudentProgressError> =
        assessment_given(Err(failure.clone()), Ok(StudentLessons::default()));

    assert_eq!(result, Err(AssessStudentProgressError::Profile(failure)));
}

#[test]
fn student_with_no_instrument_assigned_is_reported_without_fetching_lessons() {
    let result: Result<ProgressAssessment, AssessStudentProgressError> = assessment_given(
        Ok(musician(MusicianLevel::Candidate, None)),
        Err(lessons_failure()),
    );

    assert_eq!(
        result,
        Err(AssessStudentProgressError::NoInstrumentAssigned)
    );
}

#[test]
fn propagates_lessons_gateway_errors() {
    let result: Result<ProgressAssessment, AssessStudentProgressError> = assessment_given(
        Ok(musician(MusicianLevel::Candidate, Some(Instrument::Violin))),
        Err(lessons_failure()),
    );

    assert_eq!(
        result,
        Err(AssessStudentProgressError::Lessons(lessons_failure()))
    );
}

#[test]
fn propagates_unknown_level_assessment_errors() {
    let result: Result<ProgressAssessment, AssessStudentProgressError> = assessment_given(
        Ok(musician(
            MusicianLevel::Unknown("EXÓTICO".to_owned()),
            Some(Instrument::Violin),
        )),
        Ok(StudentLessons::default()),
    );

    assert_eq!(
        result,
        Err(AssessStudentProgressError::Assessment(
            AssessError::UnknownLevel("EXÓTICO".to_owned())
        ))
    );
}

#[test]
fn propagates_unpublished_requirements_assessment_errors() {
    let result: Result<ProgressAssessment, AssessStudentProgressError> = assessment_given(
        Ok(musician(
            MusicianLevel::Candidate,
            Some(Instrument::AltoClarinet),
        )),
        Ok(StudentLessons::default()),
    );

    assert_eq!(
        result,
        Err(AssessStudentProgressError::Assessment(
            AssessError::UnpublishedRequirements(Instrument::AltoClarinet)
        ))
    );
}

fn assessment_given(
    profile: Result<MusicianProfile, MusicianProfileGatewayError>,
    lessons: Result<StudentLessons, StudentLessonsGatewayError>,
) -> Result<ProgressAssessment, AssessStudentProgressError> {
    AssessStudentProgressUseCase::new(
        Arc::new(FakeMusicianProfileGateway::returning(profile)),
        Arc::new(FakeStudentLessonsGateway::returning(lessons)),
    )
    .execute(&StudentId::new("500132".to_owned()))
}

const fn musician(level: MusicianLevel, instrument: Option<Instrument>) -> MusicianProfile {
    MusicianProfile { level, instrument }
}

fn lessons_failure() -> StudentLessonsGatewayError {
    StudentLessonsGatewayError::UnableToPerformOperation {
        kind: FailureKind::Transient,
        details: "connection refused".to_owned(),
    }
}

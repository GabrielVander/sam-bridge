#![allow(clippy::panic)]

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use app_gui::api::authentication::{LoginOutcomeDto, LogoutOutcomeDto, RestoreSessionOutcomeDto};
use app_gui::api::error_report::{ErrorKindDto, ErrorReportDto};
use app_gui::api::lessons::{
    ClefDto, DateDto, LessonDto, RangeDto, RetrieveStudentLessonsOutcomeDto, StudentLessonsDto,
};
use app_gui::api::progress::{
    AssessStudentProgressOutcomeDto, CheckpointDto, CheckpointStatusDto, ProgressAssessmentDto,
    ProgressionLevelDto, RequirementStatusDto,
};
use app_gui::api::roster::{
    InstrumentDto, RetrieveAllAvailableStudentsOutcomeDto, StudentPositionDto, StudentSummaryDto,
};
use app_gui::api::{ApplicationFacade, UseCases};
use lib_authentication::{
    AuthorizationError, AuthorizationResult, AuthorizeCredentialGateway, ClearCredentialGateway,
    ClearCredentialGatewayError, Credential, Email, LoadCredentialGateway,
    LoginAndRememberCredentialsUseCase, LogoutUseCase, Password, RestoreSessionUseCase,
    SaveCredentialGateway, SaveCredentialGatewayError,
};
use lib_student::{
    AssessStudentProgressUseCase, Clef, Instrument, Lesson, MethodBook, MusicianLevel,
    MusicianProfile, MusicianProfileGateway, MusicianProfileGatewayError, OrganistLevel, Range,
    RetrieveAllAvailableStudentsUseCase, RetrieveStudentLessonsUseCase, Student, StudentGateway,
    StudentGatewayError, StudentId, StudentLessons, StudentLessonsGateway,
    StudentLessonsGatewayError, StudentPosition, StudentProfile,
};
use pretty_assertions::assert_eq;

const EMAIL: &str = "someone@example.com";
const PASSWORD: &str = "hunter2";
const STUDENT_ID: &str = "1";
const REASON: &str = "what went wrong";

#[test]
fn an_authorized_login_is_successful() {
    assert_eq!(log_in(FakeSam::default()), LoginOutcomeDto::Successful);
}

#[test]
fn a_login_sam_rejects_is_an_invalid_email_or_password() {
    let result = log_in(FakeSam {
        authorization: Ok(AuthorizationResult::Unauthorized),
        ..FakeSam::default()
    });

    assert_eq!(result, LoginOutcomeDto::InvalidEmailOrPassword);
}

#[test]
fn a_login_that_cannot_be_remembered_is_successful_with_a_local_storage_report() {
    let result = log_in(FakeSam {
        fails_to_save: true,
        ..FakeSam::default()
    });

    assert_eq!(
        result,
        LoginOutcomeDto::SuccessfulWithoutRemembering {
            report: ErrorReportDto {
                kind: ErrorKindDto::LocalStorage,
                details: format!("Unable to perform credential storage operation: {REASON}"),
            }
        }
    );
}

#[test]
fn every_kind_of_login_failure_is_reported_with_its_reason() {
    for (failure, kind) in authorization_failures() {
        let result = log_in(FakeSam {
            authorization: Err(failure),
            ..FakeSam::default()
        });

        assert_eq!(
            result,
            LoginOutcomeDto::Failure {
                report: report(kind)
            }
        );
    }
}

#[test]
fn a_remembered_credential_restores_the_session() {
    let result = restore_session(FakeSam {
        remembered: remembered_credential(),
        ..FakeSam::default()
    });

    assert_eq!(result, RestoreSessionOutcomeDto::Restored);
}

#[test]
fn without_a_remembered_credential_no_session_is_available() {
    let result = restore_session(FakeSam::default());

    assert_eq!(result, RestoreSessionOutcomeDto::NotAvailable);
}

#[test]
fn a_rejected_credential_leaves_no_session_available_whether_or_not_it_can_be_cleared() {
    for fails_to_clear in [false, true] {
        let result = restore_session(FakeSam {
            remembered: remembered_credential(),
            authorization: Ok(AuthorizationResult::Unauthorized),
            fails_to_clear,
            ..FakeSam::default()
        });

        assert_eq!(result, RestoreSessionOutcomeDto::NotAvailable);
    }
}

#[test]
fn every_kind_of_restore_failure_is_reported_with_its_reason() {
    for (failure, kind) in authorization_failures() {
        let result = restore_session(FakeSam {
            remembered: remembered_credential(),
            authorization: Err(failure),
            ..FakeSam::default()
        });

        assert_eq!(
            result,
            RestoreSessionOutcomeDto::Failure {
                report: report(kind)
            }
        );
    }
}

#[test]
fn after_logging_out_no_session_is_available() {
    let facade = facade_over(FakeSam {
        remembered: remembered_credential(),
        ..FakeSam::default()
    });

    let result = facade.logout();

    assert_eq!(result, LogoutOutcomeDto::Successful);
    assert_eq!(
        facade.restore_session(),
        RestoreSessionOutcomeDto::NotAvailable
    );
}

#[test]
fn a_logout_that_cannot_clear_the_credential_is_a_local_storage_failure() {
    let facade = facade_over(FakeSam {
        fails_to_clear: true,
        ..FakeSam::default()
    });

    let result = facade.logout();

    assert_eq!(
        result,
        LogoutOutcomeDto::Failure {
            report: ErrorReportDto {
                kind: ErrorKindDto::LocalStorage,
                details: format!("Unable to clear credentials: {REASON}"),
            }
        }
    );
}

#[test]
fn a_student_is_summarized_with_everything_the_roster_shows() {
    let facade = facade_over(FakeSam {
        students: Ok(vec![Student {
            id: StudentId::new("1".to_owned()),
            name: "Someone".to_owned(),
            position: musician_playing(Instrument::TenorSaxophone),
            location: "Somewhere".to_owned(),
        }]),
        ..FakeSam::default()
    });

    let result = facade.retrieve_all_available_students();

    assert_eq!(
        result,
        RetrieveAllAvailableStudentsOutcomeDto::Success {
            students: vec![StudentSummaryDto {
                id: "1".to_owned(),
                name: "Someone".to_owned(),
                position: StudentPositionDto::YouthService,
                location: "Somewhere".to_owned(),
                instrument: Some(InstrumentDto::TenorSaxophone),
            }]
        }
    );
}

#[test]
fn every_instrument_crosses_the_bridge() {
    let instruments = [
        (Instrument::Violin, InstrumentDto::Violin),
        (Instrument::Viola, InstrumentDto::Viola),
        (Instrument::Cello, InstrumentDto::Cello),
        (Instrument::Flute, InstrumentDto::Flute),
        (Instrument::Oboe, InstrumentDto::Oboe),
        (Instrument::Bassoon, InstrumentDto::Bassoon),
        (Instrument::Clarinet, InstrumentDto::Clarinet),
        (Instrument::AltoClarinet, InstrumentDto::AltoClarinet),
        (Instrument::BassClarinet, InstrumentDto::BassClarinet),
        (Instrument::AltoSaxophone, InstrumentDto::AltoSaxophone),
        (
            Instrument::CurvedSopranoSaxophone,
            InstrumentDto::CurvedSopranoSaxophone,
        ),
        (
            Instrument::StraightSopranoSaxophone,
            InstrumentDto::StraightSopranoSaxophone,
        ),
        (Instrument::TenorSaxophone, InstrumentDto::TenorSaxophone),
        (Instrument::Trumpet, InstrumentDto::Trumpet),
        (Instrument::Cornet, InstrumentDto::Cornet),
        (Instrument::Flugelhorn, InstrumentDto::Flugelhorn),
        (Instrument::FrenchHorn, InstrumentDto::FrenchHorn),
        (Instrument::Trombone, InstrumentDto::Trombone),
        (Instrument::Euphonium, InstrumentDto::Euphonium),
        (Instrument::Tuba, InstrumentDto::Tuba),
        (Instrument::EnglishHorn, InstrumentDto::EnglishHorn),
        (Instrument::ContraltoViolin, InstrumentDto::ContraltoViolin),
        (
            Instrument::Unknown("BANDOLIM".to_owned()),
            InstrumentDto::Unknown {
                raw: "BANDOLIM".to_owned(),
            },
        ),
    ];

    let summarized = listed_instruments(
        instruments
            .iter()
            .map(|(instrument, _)| musician_playing(instrument.clone()))
            .collect(),
    );

    assert_eq!(
        summarized,
        instruments
            .into_iter()
            .map(|(_, dto)| Some(dto))
            .collect::<Vec<_>>()
    );
}

#[test]
fn only_musicians_have_an_instrument() {
    let instruments = listed_instruments(vec![
        musician(MusicianLevel::Practice),
        StudentPosition::Organist {
            level: OrganistLevel::Practice,
        },
        StudentPosition::GemSecretary,
        StudentPosition::Unknown("Avocado".to_owned()),
    ]);

    assert_eq!(instruments, vec![None, None, None, None]);
}

#[test]
fn every_musician_level_is_a_position() {
    let positions = listed_positions(vec![
        musician(MusicianLevel::Candidate),
        musician(MusicianLevel::Practice),
        musician(MusicianLevel::YouthService),
        musician(MusicianLevel::YouthServicePractice),
        musician(MusicianLevel::OfficialService),
        musician(MusicianLevel::Officialized),
        musician(MusicianLevel::Unknown("Strawberry".to_owned())),
    ]);

    assert_eq!(
        positions,
        vec![
            StudentPositionDto::Candidate,
            StudentPositionDto::Practice,
            StudentPositionDto::YouthService,
            StudentPositionDto::YouthServicePractice,
            StudentPositionDto::OfficialService,
            StudentPositionDto::Officialized,
            StudentPositionDto::Invalid {
                raw: "Strawberry".to_owned()
            },
        ]
    );
}

#[test]
fn every_organist_level_is_a_position() {
    let levels = [
        OrganistLevel::Candidate,
        OrganistLevel::Practice,
        OrganistLevel::YouthService,
        OrganistLevel::OfficialService,
        OrganistLevel::YouthServiceHalfHour,
        OrganistLevel::Unknown("Peanuts".to_owned()),
    ];

    let positions = listed_positions(
        levels
            .into_iter()
            .map(|level| StudentPosition::Organist { level })
            .collect(),
    );

    assert_eq!(
        positions,
        vec![
            StudentPositionDto::Candidate,
            StudentPositionDto::Practice,
            StudentPositionDto::YouthService,
            StudentPositionDto::OfficialService,
            StudentPositionDto::YouthServiceHalfHour,
            StudentPositionDto::Invalid {
                raw: "Peanuts".to_owned()
            },
        ]
    );
}

#[test]
fn a_gem_secretary_is_a_position() {
    let positions = listed_positions(vec![StudentPosition::GemSecretary]);

    assert_eq!(positions, vec![StudentPositionDto::GemSecretary]);
}

#[test]
fn an_unknown_position_keeps_what_sam_wrote() {
    let positions = listed_positions(vec![StudentPosition::Unknown("Avocado".to_owned())]);

    assert_eq!(
        positions,
        vec![StudentPositionDto::Invalid {
            raw: "Avocado".to_owned()
        }]
    );
}

#[test]
fn every_kind_of_listing_failure_is_reported_with_its_reason() {
    let details = || REASON.to_owned();

    for (failure, kind) in [
        (
            StudentGatewayError::Transient { details: details() },
            ErrorKindDto::Network,
        ),
        (
            StudentGatewayError::UnexpectedResponse { details: details() },
            ErrorKindDto::UnexpectedResponse,
        ),
        (
            StudentGatewayError::SessionExpired { details: details() },
            ErrorKindDto::SessionExpired,
        ),
    ] {
        let facade = facade_over(FakeSam {
            students: Err(failure),
            ..FakeSam::default()
        });

        let result = facade.retrieve_all_available_students();

        assert_eq!(
            result,
            RetrieveAllAvailableStudentsOutcomeDto::Failure {
                report: report(kind)
            }
        );
    }
}

#[test]
fn every_field_of_a_lesson_is_carried() {
    let result = retrieve_lessons(Ok(StudentLessons {
        msa: vec![Lesson {
            id: Some("1".to_owned()),
            date: chrono::NaiveDate::from_ymd_opt(2025, 9, 9),
            phase: Some(Range::new("4.5".to_owned(), "4.5".to_owned())),
            page: Some(Range::new("30".to_owned(), "34".to_owned())),
            lesson: Some(Range::new("7".to_owned(), "8".to_owned())),
            clef: Some(Clef::G),
            description: Some("desc".to_owned()),
            instructor: Some("instructor".to_owned()),
            method: Some("method".to_owned()),
            method_books: Vec::new(),
        }],
        method: vec![Lesson::default()],
    }));

    assert_eq!(
        result,
        RetrieveStudentLessonsOutcomeDto::Success {
            lessons: StudentLessonsDto {
                msa: vec![LessonDto {
                    id: Some("1".to_owned()),
                    date: Some(DateDto {
                        year: 2025,
                        month: 9,
                        day: 9,
                    }),
                    phase: Some(RangeDto {
                        from: "4.5".to_owned(),
                        to: "4.5".to_owned(),
                    }),
                    page: Some(RangeDto {
                        from: "30".to_owned(),
                        to: "34".to_owned(),
                    }),
                    lesson: Some(RangeDto {
                        from: "7".to_owned(),
                        to: "8".to_owned(),
                    }),
                    clef: Some(ClefDto::G),
                    description: Some("desc".to_owned()),
                    instructor: Some("instructor".to_owned()),
                    method: Some("method".to_owned()),
                }],
                method: vec![LessonDto {
                    id: None,
                    date: None,
                    phase: None,
                    page: None,
                    lesson: None,
                    clef: None,
                    description: None,
                    instructor: None,
                    method: None,
                }],
            }
        }
    );
}

#[test]
fn every_clef_is_carried() {
    for (clef, expected) in [
        (Clef::G, ClefDto::G),
        (Clef::C, ClefDto::C),
        (Clef::F, ClefDto::F),
    ] {
        let result = retrieve_lessons(Ok(StudentLessons {
            msa: vec![Lesson {
                clef: Some(clef),
                ..Lesson::default()
            }],
            ..StudentLessons::default()
        }));

        let RetrieveStudentLessonsOutcomeDto::Success { lessons } = result else {
            panic!("the lessons should be retrieved, got {result:?}");
        };
        let clefs: Vec<_> = lessons.msa.into_iter().map(|lesson| lesson.clef).collect();
        assert_eq!(clefs, [Some(expected)]);
    }
}

#[test]
fn every_kind_of_lessons_failure_is_reported_with_its_reason() {
    for (failure, kind) in lessons_failures() {
        let result = retrieve_lessons(Err(failure));

        assert_eq!(
            result,
            RetrieveStudentLessonsOutcomeDto::Failure {
                report: report(kind)
            }
        );
    }
}

#[test]
fn an_assessment_carries_every_checkpoint_and_percentage() {
    let met = RequirementStatusDto {
        msa_met: true,
        method_met: true,
    };
    let only_method_met = RequirementStatusDto {
        msa_met: false,
        method_met: true,
    };
    let unmet = RequirementStatusDto {
        msa_met: false,
        method_met: false,
    };

    let result = assess_progress(FakeSam {
        profile: Ok(violinist(MusicianLevel::Candidate)),
        lessons: Ok(StudentLessons {
            msa: vec![msa_phase("6")],
            method: vec![youth_service_method()],
        }),
        ..FakeSam::default()
    });

    assert_eq!(
        result,
        AssessStudentProgressOutcomeDto::Success {
            assessment: ProgressAssessmentDto {
                checkpoints: vec![
                    CheckpointDto {
                        level: ProgressionLevelDto::Candidate,
                        status: CheckpointStatusDto::Achieved,
                        requirement: met.clone(),
                    },
                    CheckpointDto {
                        level: ProgressionLevelDto::Practice,
                        status: CheckpointStatusDto::Pending,
                        requirement: met,
                    },
                    CheckpointDto {
                        level: ProgressionLevelDto::YouthService,
                        status: CheckpointStatusDto::Pending,
                        requirement: only_method_met,
                    },
                    CheckpointDto {
                        level: ProgressionLevelDto::OfficialService,
                        status: CheckpointStatusDto::Pending,
                        requirement: unmet.clone(),
                    },
                    CheckpointDto {
                        level: ProgressionLevelDto::Officialized,
                        status: CheckpointStatusDto::Pending,
                        requirement: unmet,
                    },
                ],
                msa_relative_percent: 50.0,
                method_relative_percent: 100.0,
                combined_percent: 75.0,
                overall_checkpoint_percent: 35.0,
                next_level: Some(ProgressionLevelDto::YouthService),
            }
        }
    );
}

#[test]
fn a_checkpoint_ready_for_the_exam_is_carried_as_such() {
    let result = assess_progress(FakeSam {
        profile: Ok(violinist(MusicianLevel::Candidate)),
        lessons: Ok(StudentLessons {
            msa: vec![msa_phase("12")],
            method: vec![youth_service_method()],
        }),
        ..FakeSam::default()
    });

    let AssessStudentProgressOutcomeDto::Success { assessment } = result else {
        panic!("the progress should be assessed, got {result:?}");
    };
    let ready: Vec<_> = assessment
        .checkpoints
        .into_iter()
        .filter(|checkpoint| checkpoint.status == CheckpointStatusDto::ReadyForExam)
        .map(|checkpoint| checkpoint.level)
        .collect();
    assert_eq!(ready, [ProgressionLevelDto::YouthService]);
}

#[test]
fn an_officialized_musician_has_no_next_level() {
    let result = assess_progress_of(Ok(violinist(MusicianLevel::Officialized)));

    let AssessStudentProgressOutcomeDto::Success { assessment } = result else {
        panic!("the progress should be assessed, got {result:?}");
    };
    assert_eq!(assessment.next_level, None);
}

#[test]
fn a_student_whose_progress_cannot_be_measured_is_not_a_failure() {
    for (profile, expected) in [
        (
            StudentProfile::NotAMusician,
            AssessStudentProgressOutcomeDto::NotAMusician,
        ),
        (
            musician_profile(MusicianLevel::Candidate, None),
            AssessStudentProgressOutcomeDto::NoInstrumentAssigned,
        ),
        (
            violinist(MusicianLevel::Unknown("EXÓTICO".to_owned())),
            AssessStudentProgressOutcomeDto::UnknownLevel {
                raw_level: "EXÓTICO".to_owned(),
            },
        ),
    ] {
        assert_eq!(assess_progress_of(Ok(profile)), expected);
    }
}

#[test]
fn a_student_sam_does_not_list_is_an_unexpected_response() {
    let result = assess_progress_of(Err(MusicianProfileGatewayError::NotFound));

    assert_eq!(
        result,
        AssessStudentProgressOutcomeDto::Failure {
            report: ErrorReportDto {
                kind: ErrorKindDto::UnexpectedResponse,
                details: "no student found with the given id".to_owned(),
            }
        }
    );
}

#[test]
fn an_instrument_without_published_requirements_is_an_unknown_failure() {
    let result = assess_progress_of(Ok(musician_profile(
        MusicianLevel::Candidate,
        Some(Instrument::AltoClarinet),
    )));

    assert_eq!(
        result,
        AssessStudentProgressOutcomeDto::Failure {
            report: ErrorReportDto {
                kind: ErrorKindDto::Unknown,
                details: "no published test requirements for AltoClarinet".to_owned(),
            }
        }
    );
}

#[test]
fn every_kind_of_profile_failure_is_reported_with_its_reason() {
    let details = || REASON.to_owned();

    for (failure, kind) in [
        (
            MusicianProfileGatewayError::Transient { details: details() },
            ErrorKindDto::Network,
        ),
        (
            MusicianProfileGatewayError::UnexpectedResponse { details: details() },
            ErrorKindDto::UnexpectedResponse,
        ),
        (
            MusicianProfileGatewayError::SessionExpired { details: details() },
            ErrorKindDto::SessionExpired,
        ),
    ] {
        assert_eq!(
            assess_progress_of(Err(failure)),
            AssessStudentProgressOutcomeDto::Failure {
                report: report(kind)
            }
        );
    }
}

#[test]
fn an_assessment_without_lessons_is_reported_with_the_reason() {
    for (failure, kind) in lessons_failures() {
        let result = assess_progress(FakeSam {
            profile: Ok(violinist(MusicianLevel::Candidate)),
            lessons: Err(failure),
            ..FakeSam::default()
        });

        assert_eq!(
            result,
            AssessStudentProgressOutcomeDto::Failure {
                report: report(kind)
            }
        );
    }
}

fn log_in(sam: FakeSam) -> LoginOutcomeDto {
    facade_over(sam).login(EMAIL.to_owned(), PASSWORD.to_owned())
}

fn restore_session(sam: FakeSam) -> RestoreSessionOutcomeDto {
    facade_over(sam).restore_session()
}

fn listed_instruments(positions: Vec<StudentPosition>) -> Vec<Option<InstrumentDto>> {
    summaries_of(positions)
        .into_iter()
        .map(|summary| summary.instrument)
        .collect()
}

fn listed_positions(positions: Vec<StudentPosition>) -> Vec<StudentPositionDto> {
    summaries_of(positions)
        .into_iter()
        .map(|summary| summary.position)
        .collect()
}

fn summaries_of(positions: Vec<StudentPosition>) -> Vec<StudentSummaryDto> {
    let facade = facade_over(FakeSam {
        students: Ok(positions.into_iter().map(student).collect()),
        ..FakeSam::default()
    });

    let result = facade.retrieve_all_available_students();

    let RetrieveAllAvailableStudentsOutcomeDto::Success { students } = result else {
        panic!("the students should be listed, got {result:?}");
    };
    students
}

fn student(position: StudentPosition) -> Student {
    Student {
        id: StudentId::new(STUDENT_ID.to_owned()),
        name: "Someone".to_owned(),
        position,
        location: "Somewhere".to_owned(),
    }
}

const fn musician(level: MusicianLevel) -> StudentPosition {
    StudentPosition::Musician {
        level,
        instrument: None,
    }
}

const fn musician_playing(instrument: Instrument) -> StudentPosition {
    StudentPosition::Musician {
        level: MusicianLevel::YouthService,
        instrument: Some(instrument),
    }
}

fn retrieve_lessons(
    lessons: Result<StudentLessons, StudentLessonsGatewayError>,
) -> RetrieveStudentLessonsOutcomeDto {
    facade_over(FakeSam {
        lessons,
        ..FakeSam::default()
    })
    .retrieve_student_lessons(STUDENT_ID.to_owned())
}

fn assess_progress_of(
    profile: Result<StudentProfile, MusicianProfileGatewayError>,
) -> AssessStudentProgressOutcomeDto {
    assess_progress(FakeSam {
        profile,
        ..FakeSam::default()
    })
}

fn assess_progress(sam: FakeSam) -> AssessStudentProgressOutcomeDto {
    facade_over(sam).assess_student_progress(STUDENT_ID.to_owned())
}

const fn violinist(level: MusicianLevel) -> StudentProfile {
    musician_profile(level, Some(Instrument::Violin))
}

const fn musician_profile(level: MusicianLevel, instrument: Option<Instrument>) -> StudentProfile {
    StudentProfile::Musician(MusicianProfile { level, instrument })
}

fn msa_phase(phase: &str) -> Lesson {
    Lesson {
        phase: Some(Range::single(phase.to_owned())),
        ..Lesson::default()
    }
}

fn youth_service_method() -> Lesson {
    Lesson {
        page: Some(Range::single("35".to_owned())),
        method_books: vec![MethodBook::Laoureux1],
        ..Lesson::default()
    }
}

fn authorization_failures() -> [(AuthorizationError, ErrorKindDto); 2] {
    let details = || REASON.to_owned();

    [
        (
            AuthorizationError::Transient { details: details() },
            ErrorKindDto::Network,
        ),
        (
            AuthorizationError::UnexpectedResponse { details: details() },
            ErrorKindDto::UnexpectedResponse,
        ),
    ]
}

fn lessons_failures() -> [(StudentLessonsGatewayError, ErrorKindDto); 3] {
    let details = || REASON.to_owned();

    [
        (
            StudentLessonsGatewayError::Transient { details: details() },
            ErrorKindDto::Network,
        ),
        (
            StudentLessonsGatewayError::UnexpectedResponse { details: details() },
            ErrorKindDto::UnexpectedResponse,
        ),
        (
            StudentLessonsGatewayError::SessionExpired { details: details() },
            ErrorKindDto::SessionExpired,
        ),
    ]
}

fn report(kind: ErrorKindDto) -> ErrorReportDto {
    ErrorReportDto {
        kind,
        details: REASON.to_owned(),
    }
}

fn remembered_credential() -> Mutex<Option<Credential>> {
    Mutex::new(Some(Credential::new(
        Email::new(EMAIL.to_owned()),
        Password::new(PASSWORD.to_owned()),
    )))
}

fn facade_over(sam: FakeSam) -> ApplicationFacade {
    let sam = Arc::new(sam);

    ApplicationFacade::new(UseCases {
        login_and_remember_credentials: LoginAndRememberCredentialsUseCase::new(
            sam.clone(),
            sam.clone(),
        ),
        restore_session: RestoreSessionUseCase::new(sam.clone(), sam.clone(), sam.clone()),
        logout: LogoutUseCase::new(sam.clone()),
        retrieve_all_available_students: RetrieveAllAvailableStudentsUseCase::new(sam.clone()),
        retrieve_student_lessons: RetrieveStudentLessonsUseCase::new(sam.clone()),
        assess_student_progress: AssessStudentProgressUseCase::new(sam.clone(), sam),
    })
}

/// The site and the credential store behind the facade. By default SAM authorizes everyone
/// and has nothing recorded.
struct FakeSam {
    authorization: Result<AuthorizationResult, AuthorizationError>,
    remembered: Mutex<Option<Credential>>,
    fails_to_save: bool,
    fails_to_clear: bool,
    students: Result<Vec<Student>, StudentGatewayError>,
    profile: Result<StudentProfile, MusicianProfileGatewayError>,
    lessons: Result<StudentLessons, StudentLessonsGatewayError>,
}

impl Default for FakeSam {
    fn default() -> Self {
        Self {
            authorization: Ok(AuthorizationResult::Authorized),
            remembered: Mutex::default(),
            fails_to_save: false,
            fails_to_clear: false,
            students: Ok(Vec::new()),
            profile: Err(MusicianProfileGatewayError::NotFound),
            lessons: Ok(StudentLessons::default()),
        }
    }
}

impl FakeSam {
    fn remembered(&self) -> MutexGuard<'_, Option<Credential>> {
        self.remembered
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

impl AuthorizeCredentialGateway for FakeSam {
    fn authorize(&self, _: &Credential) -> Result<AuthorizationResult, AuthorizationError> {
        self.authorization.clone()
    }
}

impl SaveCredentialGateway for FakeSam {
    fn save(&self, credential: &Credential) -> Result<(), SaveCredentialGatewayError> {
        if self.fails_to_save {
            return Err(SaveCredentialGatewayError::UnableToPerformOperation {
                details: REASON.to_owned(),
            });
        }
        *self.remembered() = Some(credential.clone());
        Ok(())
    }
}

impl LoadCredentialGateway for FakeSam {
    fn load(&self) -> Option<Credential> {
        self.remembered().clone()
    }
}

impl ClearCredentialGateway for FakeSam {
    fn clear(&self) -> Result<(), ClearCredentialGatewayError> {
        if self.fails_to_clear {
            return Err(ClearCredentialGatewayError::UnableToPerformOperation {
                details: REASON.to_owned(),
            });
        }
        *self.remembered() = None;
        Ok(())
    }
}

impl StudentGateway for FakeSam {
    fn get_available_records(&self) -> Result<Vec<Student>, StudentGatewayError> {
        self.students.clone()
    }
}

impl MusicianProfileGateway for FakeSam {
    fn get_by_id(&self, id: &StudentId) -> Result<StudentProfile, MusicianProfileGatewayError> {
        assert_eq!(id.as_str(), STUDENT_ID);
        self.profile.clone()
    }
}

impl StudentLessonsGateway for FakeSam {
    fn get_all_for_student_with_id(
        &self,
        id: &StudentId,
    ) -> Result<StudentLessons, StudentLessonsGatewayError> {
        assert_eq!(id.as_str(), STUDENT_ID);
        self.lessons.clone()
    }
}

#![allow(clippy::panic)]

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use app_gui::api::{ApplicationFacade, UseCases};
use app_gui::authentication::adapters::auth_presenter::AuthUseCases;
use app_gui::errors::adapters::error_report::{ErrorKindDto, ErrorReportDto};
use app_gui::lessons::adapters::lessons_presenter::LessonsUseCases;
use app_gui::roster::adapters::student::{
    InstrumentDto, RetrieveAllAvailableStudentsOutcomeDto, StudentPositionDto, StudentSummaryDto,
};
use lib_authentication::{
    AuthorizationError, AuthorizationResult, AuthorizeCredentialGateway, ClearCredentialGateway,
    ClearCredentialGatewayError, Credential, LoadCredentialGateway,
    LoginAndRememberCredentialsUseCase, LogoutUseCase, RestoreSessionUseCase,
    SaveCredentialGateway, SaveCredentialGatewayError,
};
use lib_student::{
    AssessStudentProgressUseCase, Instrument, MusicianLevel, MusicianProfileGateway,
    MusicianProfileGatewayError, OrganistLevel, RetrieveAllAvailableStudentsUseCase,
    RetrieveStudentLessonsUseCase, Student, StudentGateway, StudentGatewayError, StudentId,
    StudentLessons, StudentLessonsGateway, StudentLessonsGatewayError, StudentPosition,
    StudentProfile,
};
use pretty_assertions::assert_eq;

const STUDENT_ID: &str = "1";
const REASON: &str = "what went wrong";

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

fn report(kind: ErrorKindDto) -> ErrorReportDto {
    ErrorReportDto {
        kind,
        details: REASON.to_owned(),
    }
}

fn facade_over(sam: FakeSam) -> ApplicationFacade {
    let sam = Arc::new(sam);

    let authentication = AuthUseCases {
        login_and_remember_credentials: LoginAndRememberCredentialsUseCase::new(
            sam.clone(),
            sam.clone(),
        ),
        restore_session: RestoreSessionUseCase::new(sam.clone(), sam.clone(), sam.clone()),
        logout: LogoutUseCase::new(sam.clone()),
    };

    let lessons = LessonsUseCases {
        retrieve_student_lessons: RetrieveStudentLessonsUseCase::new(sam.clone()),
        assess_student_progress: AssessStudentProgressUseCase::new(sam.clone(), sam.clone()),
    };

    ApplicationFacade::new(
        authentication,
        lessons,
        UseCases {
            retrieve_all_available_students: RetrieveAllAvailableStudentsUseCase::new(sam),
        },
    )
}

/// The site and the credential store behind the facade. By default SAM authorizes everyone
/// and has nothing recorded.
struct FakeSam {
    authorization: Result<AuthorizationResult, AuthorizationError>,
    remembered: Mutex<Option<Credential>>,
    students: Result<Vec<Student>, StudentGatewayError>,
    profile: Result<StudentProfile, MusicianProfileGatewayError>,
    lessons: Result<StudentLessons, StudentLessonsGatewayError>,
}

impl Default for FakeSam {
    fn default() -> Self {
        Self {
            authorization: Ok(AuthorizationResult::Authorized),
            remembered: Mutex::default(),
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

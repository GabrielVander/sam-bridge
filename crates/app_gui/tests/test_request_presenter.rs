#![allow(clippy::panic, clippy::panic_in_result_fn, clippy::unwrap_used)]

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use app_gui::errors::adapters::error_report::{ErrorKindDto, ErrorReportDto};
use app_gui::lessons::adapters::lessons_state::DateDto;
use app_gui::test_request::adapters::student_record_from_sam::StudentRecordFromSam;
use app_gui::test_request::adapters::test_request_presenter::{
    TestRequestPresenter, TestRequestUseCases,
};
use app_gui::test_request::adapters::test_request_state::{
    RequestKindDto, TestRequestDto, TestRequestState,
};
use chrono::NaiveDate;
use lib_student::{
    Instrument, Lesson, MusicianLevel, OrganistLevel, Student, StudentGateway, StudentGatewayError,
    StudentId, StudentLessons, StudentLessonsGateway, StudentLessonsGatewayError, StudentPosition,
};
use lib_test_request::{
    CalendarGateway, DraftTestRequestUseCase, FormTypesetterGateway, RenderTestRequestUseCase,
    RenderedForm, RequestKind, TestRequest, TypesettingError,
};
use pretty_assertions::assert_eq;

const STUDENT_ID: &str = "500132";
const REASON: &str = "what went wrong";
const SOON: Duration = Duration::from_secs(5);

#[test]
fn it_starts_idle() {
    let presenter = presenter_over(FakeSam::default());

    assert_eq!(presenter.states().current(), TestRequestState::Idle);
}

#[test]
fn drafting_shows_the_drafted_request_with_its_typeset_form() {
    let presenter = presenter_over(FakeSam::listing("Maria Silva", "Jardim Esperança"));
    let states = states_of(&presenter);

    presenter.draft(STUDENT_ID.to_owned());

    assert_eq!(states.recv_timeout(SOON), Ok(TestRequestState::Idle));
    assert_eq!(states.recv_timeout(SOON), Ok(TestRequestState::Drafting));
    assert_eq!(
        states.recv_timeout(SOON),
        Ok(TestRequestState::Editing {
            request: Box::new(TestRequestDto {
                student: "Maria Silva".to_owned(),
                congregation: "Jardim Esperança".to_owned(),
                ..blank_request()
            }),
            pdf: b"PDF of Maria Silva".to_vec(),
            preview: b"PNG of Maria Silva".to_vec(),
            file_name: "Pedido de teste - Maria Silva.pdf".to_owned(),
        })
    );
}

#[test]
fn each_level_sam_lists_is_drafted_for_the_test_that_follows_it() {
    let levels = [
        MusicianLevel::Candidate,
        MusicianLevel::Practice,
        MusicianLevel::YouthService,
        MusicianLevel::YouthServicePractice,
        MusicianLevel::OfficialService,
        MusicianLevel::Officialized,
        MusicianLevel::Unknown("NOVO".to_owned()),
    ];

    let kinds = levels.map(|level| drafted_for(musician_at(level)).kind);

    assert_eq!(
        kinds,
        [
            Some(RequestKindDto::YouthMeeting),
            Some(RequestKindDto::YouthMeeting),
            Some(RequestKindDto::OfficialService),
            Some(RequestKindDto::OfficialService),
            Some(RequestKindDto::InstrumentChange),
            Some(RequestKindDto::InstrumentChange),
            None,
        ]
    );
}

#[test]
fn each_instrument_is_written_by_its_portuguese_name() {
    let instruments = [
        (Instrument::Violin, "Violino"),
        (Instrument::Viola, "Viola"),
        (Instrument::Cello, "Violoncelo"),
        (Instrument::Flute, "Flauta"),
        (Instrument::Oboe, "Oboé"),
        (Instrument::Bassoon, "Fagote"),
        (Instrument::Clarinet, "Clarinete"),
        (Instrument::AltoClarinet, "Clarinete alto"),
        (Instrument::BassClarinet, "Clarinete baixo"),
        (Instrument::AltoSaxophone, "Saxofone alto"),
        (Instrument::CurvedSopranoSaxophone, "Saxofone soprano curvo"),
        (
            Instrument::StraightSopranoSaxophone,
            "Saxofone soprano reto",
        ),
        (Instrument::TenorSaxophone, "Saxofone tenor"),
        (Instrument::Trumpet, "Trompete"),
        (Instrument::Cornet, "Cornet"),
        (Instrument::Flugelhorn, "Flugelhorn"),
        (Instrument::FrenchHorn, "Trompa"),
        (Instrument::Trombone, "Trombone"),
        (Instrument::Euphonium, "Euphonium"),
        (Instrument::Tuba, "Tuba"),
        (Instrument::EnglishHorn, "Corne inglês"),
        (Instrument::ContraltoViolin, "Violino contralto"),
        (Instrument::Unknown("BANDOLIM".to_owned()), "BANDOLIM"),
    ];

    for (instrument, name) in instruments {
        let request = drafted_for(StudentPosition::Musician {
            level: MusicianLevel::Candidate,
            instrument: Some(instrument),
        });

        assert_eq!(request.instrument, name);
    }
}

#[test]
fn the_method_is_the_one_of_the_most_recent_method_lesson() {
    let sam = FakeSam {
        lessons: Ok(StudentLessons {
            msa: vec![method_lesson("2026-11-30", "MSA")],
            method: vec![
                method_lesson("2026-01-10", "Laoureux 1"),
                method_lesson("2026-06-02", "Laoureux 3"),
                method_lesson("2026-03-15", "Laoureux 2"),
            ],
        }),
        ..FakeSam::listing("Maria Silva", "Centro")
    };

    let request = drafted_by(sam);

    assert_eq!(request.method, "Laoureux 3");
}

#[test]
fn someone_who_is_not_a_musician_is_drafted_without_a_kind_or_instrument() {
    let request = drafted_for(StudentPosition::Organist {
        level: OrganistLevel::Candidate,
    });

    assert_eq!((request.kind, request.instrument.as_str()), (None, ""));
}

#[test]
fn a_student_sam_does_not_list_is_an_unexpected_response() {
    let report = failure_drafting_with(FakeSam::default());

    assert_eq!(report.kind, ErrorKindDto::UnexpectedResponse);
    assert!(report.details.contains(STUDENT_ID), "{}", report.details);
}

#[test]
fn every_failure_to_list_the_student_keeps_its_kind_and_reason() {
    let failures = [
        StudentGatewayError::Transient {
            details: REASON.to_owned(),
        },
        StudentGatewayError::UnexpectedResponse {
            details: REASON.to_owned(),
        },
        StudentGatewayError::SessionExpired {
            details: REASON.to_owned(),
        },
    ];

    let reports = failures.map(|failure| {
        failure_drafting_with(FakeSam {
            students: Err(failure),
            ..FakeSam::default()
        })
    });

    assert_eq!(reports, reasons_of_every_kind());
}

#[test]
fn every_failure_to_retrieve_the_lessons_keeps_its_kind_and_reason() {
    let failures = [
        StudentLessonsGatewayError::Transient {
            details: REASON.to_owned(),
        },
        StudentLessonsGatewayError::UnexpectedResponse {
            details: REASON.to_owned(),
        },
        StudentLessonsGatewayError::SessionExpired {
            details: REASON.to_owned(),
        },
    ];

    let reports = failures.map(|failure| {
        failure_drafting_with(FakeSam {
            lessons: Err(failure),
            ..FakeSam::listing("Maria Silva", "Centro")
        })
    });

    assert_eq!(reports, reasons_of_every_kind());
}

#[test]
fn a_revised_request_is_typeset_again_as_revised() {
    let presenter = presenter_over(FakeSam::listing("Maria Silva", "Centro"));
    presenter.draft(STUDENT_ID.to_owned());
    let revised = TestRequestDto {
        student: "Maria S. Silva".to_owned(),
        locality: "Campinas".to_owned(),
        kind: Some(RequestKindDto::InstrumentChange),
        changed_from: "Violino".to_owned(),
        changed_to: "Viola".to_owned(),
        ..blank_request()
    };

    presenter.revise(revised.clone());

    assert_eq!(
        presenter.states().current(),
        TestRequestState::Editing {
            request: Box::new(revised),
            pdf: b"PDF of Maria S. Silva".to_vec(),
            preview: b"PNG of Maria S. Silva".to_vec(),
            file_name: "Pedido de teste - Maria S. Silva.pdf".to_owned(),
        }
    );
}

#[test]
fn each_kind_chosen_is_typeset_as_that_kind() {
    let typesetter = Arc::new(RecordingTypesetter::default());
    let presenter = presenter_typesetting_with(FakeSam::default(), typesetter.clone());

    for kind in [
        None,
        Some(RequestKindDto::YouthMeeting),
        Some(RequestKindDto::OfficialService),
        Some(RequestKindDto::InstrumentChange),
    ] {
        presenter.revise(TestRequestDto {
            kind,
            changed_from: "Violino".to_owned(),
            changed_to: "Viola".to_owned(),
            ..blank_request()
        });
    }

    assert_eq!(
        typesetter.kinds_typeset(),
        [
            None,
            Some(RequestKind::YouthMeeting),
            Some(RequestKind::OfficialService),
            Some(RequestKind::InstrumentChange {
                from: "Violino".to_owned(),
                to: "Viola".to_owned(),
            }),
        ]
    );
}

#[test]
fn a_revision_on_a_day_that_does_not_exist_is_a_failure() {
    let presenter = presenter_over(FakeSam::default());
    let impossible = TestRequestDto {
        date: DateDto {
            year: 2026,
            month: 2,
            day: 30,
        },
        ..blank_request()
    };

    presenter.revise(impossible);

    assert!(presenter.states().shows(|state| matches!(
        state,
        TestRequestState::Failure { report } if report.kind == ErrorKindDto::Unknown
    )));
}

#[test]
fn a_form_that_cannot_be_typeset_is_an_unknown_failure_with_its_reason() {
    let presenter = presenter_typesetting_with(FakeSam::default(), Arc::new(FailingTypesetter));

    presenter.revise(blank_request());

    assert_eq!(
        presenter.states().current(),
        TestRequestState::Failure {
            report: ErrorReportDto {
                kind: ErrorKindDto::Unknown,
                details: REASON.to_owned(),
            }
        }
    );
}

#[test]
fn a_panic_while_typesetting_is_a_failure_instead_of_an_endless_wait() {
    let presenter = presenter_typesetting_with(
        FakeSam::listing("Maria Silva", "Centro"),
        Arc::new(PanickingTypesetter),
    );

    presenter.draft(STUDENT_ID.to_owned());

    assert!(
        presenter
            .states()
            .shows(|state| matches!(state, TestRequestState::Failure { .. }))
    );
}

#[test]
fn a_late_form_of_an_earlier_revision_is_ignored() {
    let (typesetting, typesetting_started) = mpsc::channel();
    let (release, released) = mpsc::channel();
    let typesetter = Arc::new(GatedTypesetter {
        held_student: "Earlier".to_owned(),
        started: Mutex::new(typesetting),
        released: Mutex::new(released),
    });
    let presenter = presenter_typesetting_with(FakeSam::default(), typesetter);
    let later = TestRequestDto {
        student: "Later".to_owned(),
        ..blank_request()
    };

    thread::scope(|scope| {
        scope.spawn(|| {
            presenter.revise(TestRequestDto {
                student: "Earlier".to_owned(),
                ..blank_request()
            });
        });
        typesetting_started.recv_timeout(SOON).unwrap();

        presenter.revise(later.clone());
        release.send(()).unwrap();
    });

    assert!(presenter.states().shows(|state| matches!(
        state,
        TestRequestState::Editing { request, .. } if **request == later
    )));
}

#[test]
fn a_form_of_a_name_with_slashes_is_named_without_them() {
    let presenter = presenter_over(FakeSam::default());

    presenter.revise(TestRequestDto {
        student: "Ana/Beto\\Silva".to_owned(),
        ..blank_request()
    });

    assert!(presenter.states().shows(|state| matches!(
        state,
        TestRequestState::Editing { file_name, .. } if file_name == "Pedido de teste - Ana-Beto-Silva.pdf"
    )));
}

#[test]
fn a_form_without_a_student_is_named_after_the_form_alone() {
    let presenter = presenter_over(FakeSam::default());

    presenter.revise(blank_request());

    assert!(presenter.states().shows(|state| matches!(
        state,
        TestRequestState::Editing { file_name, .. } if file_name == "Pedido de teste.pdf"
    )));
}

fn reasons_of_every_kind() -> [ErrorReportDto; 3] {
    [
        ErrorKindDto::Network,
        ErrorKindDto::UnexpectedResponse,
        ErrorKindDto::SessionExpired,
    ]
    .map(|kind| ErrorReportDto {
        kind,
        details: REASON.to_owned(),
    })
}

fn failure_drafting_with(sam: FakeSam) -> ErrorReportDto {
    let presenter = presenter_over(sam);

    presenter.draft(STUDENT_ID.to_owned());
    match presenter.states().current() {
        TestRequestState::Failure { report } => report,
        other => panic!("not a failure: {other:?}"),
    }
}

fn method_lesson(date: &str, method: &str) -> Lesson {
    Lesson {
        date: Some(date.parse().unwrap()),
        method: Some(method.to_owned()),
        ..Lesson::default()
    }
}

fn drafted_for(position: StudentPosition) -> TestRequestDto {
    drafted_by(FakeSam::listing_as(position))
}

fn drafted_by(sam: FakeSam) -> TestRequestDto {
    let presenter = presenter_over(sam);

    presenter.draft(STUDENT_ID.to_owned());
    match presenter.states().current() {
        TestRequestState::Editing { request, .. } => *request,
        other => panic!("not drafted: {other:?}"),
    }
}

const fn musician_at(level: MusicianLevel) -> StudentPosition {
    StudentPosition::Musician {
        level,
        instrument: None,
    }
}

const fn blank_request() -> TestRequestDto {
    TestRequestDto {
        date: DateDto {
            year: 2026,
            month: 12,
            day: 17,
        },
        locality: String::new(),
        student: String::new(),
        congregation: String::new(),
        instrument: String::new(),
        method: String::new(),
        kind: None,
        changed_from: String::new(),
        changed_to: String::new(),
    }
}

fn states_of(presenter: &TestRequestPresenter) -> Receiver<TestRequestState> {
    let (sender, states) = mpsc::channel();

    presenter
        .states()
        .subscribe(move |state| sender.send(state).is_ok());
    states
}

fn presenter_over(sam: FakeSam) -> TestRequestPresenter {
    presenter_typesetting_with(sam, Arc::new(NamingTypesetter))
}

fn presenter_typesetting_with(
    sam: FakeSam,
    typesetter: Arc<dyn FormTypesetterGateway>,
) -> TestRequestPresenter {
    let sam = Arc::new(sam);
    let records = StudentRecordFromSam::new(sam.clone(), sam);

    TestRequestPresenter::new(TestRequestUseCases {
        draft_test_request: DraftTestRequestUseCase::new(Arc::new(records), Arc::new(Today)),
        render_test_request: RenderTestRequestUseCase::new(typesetter),
    })
}

/// By default SAM lists nobody and records no lessons.
struct FakeSam {
    students: Result<Vec<Student>, StudentGatewayError>,
    lessons: Result<StudentLessons, StudentLessonsGatewayError>,
}

impl FakeSam {
    fn listing(name: &str, location: &str) -> Self {
        Self::listing_student(Student {
            id: StudentId::new(STUDENT_ID.to_owned()),
            name: name.to_owned(),
            position: StudentPosition::Unknown(String::new()),
            location: location.to_owned(),
        })
    }

    fn listing_as(position: StudentPosition) -> Self {
        Self::listing_student(Student {
            id: StudentId::new(STUDENT_ID.to_owned()),
            name: String::new(),
            position,
            location: String::new(),
        })
    }

    fn listing_student(student: Student) -> Self {
        Self {
            students: Ok(vec![student]),
            ..Self::default()
        }
    }
}

impl Default for FakeSam {
    fn default() -> Self {
        Self {
            students: Ok(Vec::new()),
            lessons: Ok(StudentLessons::default()),
        }
    }
}

impl StudentGateway for FakeSam {
    fn get_available_records(&self) -> Result<Vec<Student>, StudentGatewayError> {
        self.students.clone()
    }
}

impl StudentLessonsGateway for FakeSam {
    fn get_all_for_student_with_id(
        &self,
        _id: &StudentId,
    ) -> Result<StudentLessons, StudentLessonsGatewayError> {
        self.lessons.clone()
    }
}

struct Today;

impl CalendarGateway for Today {
    fn today(&self) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 17).unwrap()
    }
}

/// Typesets a request as bytes that name its student.
struct NamingTypesetter;

impl FormTypesetterGateway for NamingTypesetter {
    fn typeset(&self, request: &TestRequest) -> Result<RenderedForm, TypesettingError> {
        Ok(RenderedForm {
            pdf: format!("PDF of {}", request.student).into_bytes(),
            preview: format!("PNG of {}", request.student).into_bytes(),
        })
    }
}

/// Remembers the kind of every request it typesets.
#[derive(Default)]
struct RecordingTypesetter {
    kinds: Mutex<Vec<Option<RequestKind>>>,
}

impl RecordingTypesetter {
    fn kinds_typeset(&self) -> Vec<Option<RequestKind>> {
        self.kinds.lock().unwrap().clone()
    }
}

impl FormTypesetterGateway for RecordingTypesetter {
    fn typeset(&self, request: &TestRequest) -> Result<RenderedForm, TypesettingError> {
        self.kinds.lock().unwrap().push(request.kind.clone());
        NamingTypesetter.typeset(request)
    }
}

struct FailingTypesetter;

impl FormTypesetterGateway for FailingTypesetter {
    fn typeset(&self, _request: &TestRequest) -> Result<RenderedForm, TypesettingError> {
        Err(TypesettingError {
            details: REASON.to_owned(),
        })
    }
}

struct PanickingTypesetter;

impl FormTypesetterGateway for PanickingTypesetter {
    fn typeset(&self, _request: &TestRequest) -> Result<RenderedForm, TypesettingError> {
        panic!("{REASON}")
    }
}

/// Typesets like `NamingTypesetter`, but holds the held student's form until released.
struct GatedTypesetter {
    held_student: String,
    started: Mutex<Sender<()>>,
    released: Mutex<Receiver<()>>,
}

impl FormTypesetterGateway for GatedTypesetter {
    fn typeset(&self, request: &TestRequest) -> Result<RenderedForm, TypesettingError> {
        if request.student == self.held_student {
            self.started.lock().unwrap().send(()).unwrap();
            self.released.lock().unwrap().recv_timeout(SOON).unwrap();
        }
        NamingTypesetter.typeset(request)
    }
}

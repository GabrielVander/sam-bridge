#![allow(clippy::panic, clippy::unwrap_used)]

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread;

use app_gui::errors::adapters::error_report::{ErrorKindDto, ErrorReportDto};
use app_gui::roster::adapters::roster_presenter::RosterPresenter;
use app_gui::roster::adapters::roster_state::{
    LocationFilterDto, RosterListingDto, RosterState, StudentItemDto,
};
use app_gui::roster::adapters::student::{InstrumentDto, StudentPositionDto};
use lib_student::{
    Instrument, MusicianLevel, RetrieveAllAvailableStudentsUseCase, Student, StudentGateway,
    StudentGatewayError, StudentId, StudentPosition,
};
use pretty_assertions::assert_eq;

const REASON: &str = "what went wrong";

#[test]
fn opening_the_roster_loads_it_until_sam_answers() {
    let (answer, answers) = mpsc::channel();
    let answers = Mutex::new(answers);
    let presenter = presenter_over(move || answers.lock().unwrap().recv().unwrap());
    let states = states_of(&presenter);
    assert_eq!(states.recv(), Ok(RosterState::Idle));

    thread::scope(|scope| {
        scope.spawn(|| presenter.open());
        assert_eq!(states.recv(), Ok(RosterState::Loading));

        answer.send(Ok(Vec::new())).unwrap();
        assert_eq!(
            states.recv(),
            Ok(RosterState::Loaded {
                listing: RosterListingDto::NoStudents,
                available_locations: Vec::new(),
                location_filter: LocationFilterDto::Any,
                can_clear_search: false,
                is_filtering: false,
            })
        );
    });
}

#[test]
fn the_roster_lists_the_students_with_everything_a_card_shows() {
    let presenter = opened_with(vec![Student {
        id: StudentId::new("500132".to_owned()),
        name: "jane doe".to_owned(),
        position: StudentPosition::Musician {
            level: MusicianLevel::YouthService,
            instrument: Some(Instrument::TenorSaxophone),
        },
        location: "Somewhere".to_owned(),
    }]);

    assert_eq!(
        listed(&presenter),
        [StudentItemDto {
            id: "500132".to_owned(),
            name: "jane doe".to_owned(),
            initial: "J".to_owned(),
            location: "Somewhere".to_owned(),
            position: StudentPositionDto::YouthService,
            instrument: Some(InstrumentDto::TenorSaxophone),
            can_open: true,
        }]
    );
}

#[test]
fn a_student_without_an_id_cannot_be_opened() {
    let presenter = opened_with(vec![Student {
        id: StudentId::new(String::new()),
        ..student("Jane Doe", "Somewhere")
    }]);

    let can_open: Vec<_> = listed(&presenter)
        .iter()
        .map(|item| item.can_open)
        .collect();
    assert_eq!(can_open, [false]);
}

#[test]
fn the_initial_is_the_whole_first_character_or_a_question_mark_without_a_name() {
    let presenter = opened_with(named(&["ágata", "𝄞 Clave", ""]));

    let initials: Vec<_> = listed(&presenter)
        .into_iter()
        .map(|item| item.initial)
        .collect();
    assert_eq!(initials, ["Á", "𝄞", "?"]);
}

fn named(names: &[&str]) -> Vec<Student> {
    names
        .iter()
        .map(|name| student(name, "Somewhere"))
        .collect()
}

fn student(name: &str, location: &str) -> Student {
    Student {
        id: StudentId::new("1".to_owned()),
        name: name.to_owned(),
        position: StudentPosition::GemSecretary,
        location: location.to_owned(),
    }
}

#[test]
fn a_roster_that_cannot_be_read_says_why() {
    let details = || REASON.to_owned();

    for (refusal, kind) in [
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
        let presenter = presenter_over(move || Err(refusal.clone()));

        presenter.open();

        assert_eq!(presenter.states().current(), failure(kind));
    }
}

#[test]
fn a_panic_while_loading_is_a_failure_naming_it() {
    let presenter = presenter_over(|| panic!("{REASON}"));

    presenter.open();

    assert_eq!(presenter.states().current(), failure(ErrorKindDto::Unknown));
}

#[test]
fn opening_the_roster_again_loads_nothing_even_while_the_first_still_loads() {
    let loads = Arc::new(AtomicUsize::new(0));
    let (first_asked, asked) = mpsc::channel();
    let (answer, answers) = mpsc::channel();
    let answers = Mutex::new(answers);
    let started = loads.clone();
    let presenter = presenter_over(move || {
        if started.fetch_add(1, Ordering::SeqCst) == 0 {
            first_asked.send(()).unwrap();
            answers.lock().unwrap().recv().unwrap();
        }
        Ok(named(&["Ana"]))
    });

    thread::scope(|scope| {
        scope.spawn(|| presenter.open());
        asked.recv().unwrap();
        presenter.open();
        answer.send(()).unwrap();
    });
    presenter.open();

    assert_eq!(loads.load(Ordering::SeqCst), 1);
}

#[test]
fn loading_again_after_a_failure_lists_the_students() {
    let answers = Mutex::new(vec![
        Ok(named(&["Ana"])),
        Err(StudentGatewayError::Transient {
            details: REASON.to_owned(),
        }),
    ]);
    let presenter = presenter_over(move || answers.lock().unwrap().pop().unwrap());
    presenter.open();
    let states = states_of(&presenter);

    presenter.load();

    assert_eq!(states.try_iter().nth(1), Some(RosterState::Loading));
    assert_eq!(listed_names(&presenter), ["Ana"]);
}

fn listed_names(presenter: &RosterPresenter) -> Vec<String> {
    listed(presenter)
        .into_iter()
        .map(|item| item.name)
        .collect()
}

fn failure(kind: ErrorKindDto) -> RosterState {
    RosterState::Failure {
        report: ErrorReportDto {
            kind,
            details: REASON.to_owned(),
        },
    }
}

fn opened_with(students: Vec<Student>) -> RosterPresenter {
    let presenter = presenter_over(move || Ok(students.clone()));
    presenter.open();
    presenter
}

fn listed(presenter: &RosterPresenter) -> Vec<StudentItemDto> {
    let state = presenter.states().current();
    let RosterState::Loaded {
        listing: RosterListingDto::Matches { students },
        ..
    } = state
    else {
        panic!("some students should be listed, got {state:?}");
    };
    students
}

fn states_of(presenter: &RosterPresenter) -> Receiver<RosterState> {
    let (subscriber, states) = mpsc::channel();
    presenter
        .states()
        .subscribe(move |state| subscriber.send(state).is_ok());
    states
}

fn presenter_over(
    students: impl Fn() -> Result<Vec<Student>, StudentGatewayError> + Send + Sync + 'static,
) -> RosterPresenter {
    RosterPresenter::new(RetrieveAllAvailableStudentsUseCase::new(Arc::new(
        FakeSam { students },
    )))
}

struct FakeSam<Students> {
    students: Students,
}

impl<Students> StudentGateway for FakeSam<Students>
where
    Students: Fn() -> Result<Vec<Student>, StudentGatewayError> + Send + Sync,
{
    fn get_available_records(&self) -> Result<Vec<Student>, StudentGatewayError> {
        (self.students)()
    }
}

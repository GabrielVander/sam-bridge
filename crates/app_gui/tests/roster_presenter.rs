#![allow(clippy::panic, clippy::unwrap_used)]

use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use app_gui::errors::adapters::error_report::{ErrorKindDto, ErrorReportDto};
use app_gui::roster::adapters::gateways::ChosenLocationsGateway;
use app_gui::roster::adapters::roster_presenter::RosterPresenter;
use app_gui::roster::adapters::roster_state::{
    LocationFilterDto, RosterListingDto, RosterState, StudentItemDto,
};
use app_gui::roster::adapters::student::{InstrumentDto, StudentPositionDto};
use lib_student::{
    Instrument, MusicianLevel, OrganistLevel, RetrieveAllAvailableStudentsUseCase, Student,
    StudentGateway, StudentGatewayError, StudentId, StudentPosition,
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

fn locations(names: &[&str]) -> Vec<String> {
    names.iter().map(|&name| name.to_owned()).collect()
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

#[test]
fn searching_ignores_accents_case_and_surrounding_spaces() {
    let presenter = opened_with(named(&["João Silva", "Maria Souza"]));

    presenter.search("  JOAO ");

    assert_eq!(listed_names(&presenter), ["João Silva"]);
}

#[test]
fn every_searched_word_must_be_part_of_a_word_of_the_name_wherever_it_is() {
    let long_name = "Maria Aparecida da Conceição dos Santos Oliveira Pereira";
    let presenter = opened_with(named(&[long_name, "Pedro Santos"]));

    for (searched, found) in [
        ("pereira", vec![long_name]),
        ("ereir", vec![long_name]),
        ("santos", vec![long_name, "Pedro Santos"]),
        ("santos pedro", vec!["Pedro Santos"]),
    ] {
        presenter.search(searched);

        assert_eq!(listed_names(&presenter), found, "searching {searched}");
    }
}

#[test]
fn searching_tolerates_more_typos_in_longer_words() {
    let presenter = opened_with(named(&["Ana", "Maria Souza", "Aparecida Lima"]));

    for (searched, found) in [
        ("mria", Some("Maria Souza")),
        ("msria", Some("Maria Souza")),
        ("amria", Some("Maria Souza")),
        ("mrla", None),
        ("aparesidda", Some("Aparecida Lima")),
        ("aqa", None),
    ] {
        presenter.search(searched);

        assert_eq!(
            first_listed(&presenter).as_deref(),
            found,
            "searching {searched}"
        );
    }
}

#[test]
fn names_holding_the_search_come_before_the_ones_a_typo_away() {
    let presenter = opened_with(named(&["Mario", "Maria Lima", "Marta", "Ana Maria"]));

    presenter.search("maria");

    assert_eq!(
        listed_names(&presenter),
        ["Maria Lima", "Ana Maria", "Mario", "Marta"]
    );
}

#[test]
fn a_search_can_be_cleared_only_while_there_is_one() {
    let presenter = opened_with(named(&["Ana", "Beto"]));
    assert!(!can_clear_search(&presenter));

    presenter.search("ana");
    assert!(can_clear_search(&presenter));

    presenter.clear_search();
    assert!(!can_clear_search(&presenter));
    assert_eq!(listed_names(&presenter), ["Ana", "Beto"]);
}

#[test]
fn the_searched_name_is_kept_for_the_search_field() {
    let presenter = opened_with(named(&["Ana"]));
    assert_eq!(presenter.searched_name(), "");

    presenter.search(" Ána ");

    assert_eq!(presenter.searched_name(), " Ána ");
}

#[test]
fn each_named_location_is_offered_once_in_alphabetical_order() {
    let presenter = opened_with(
        ["Vila Nova", "Centro", "Jardim", "Centro", ""]
            .iter()
            .map(|location| student("Someone", location))
            .collect(),
    );

    let RosterState::Loaded {
        available_locations,
        ..
    } = presenter.states().current()
    else {
        panic!("the roster should be loaded");
    };
    assert_eq!(available_locations, ["Centro", "Jardim", "Vila Nova"]);
}

#[test]
fn choosing_locations_lists_only_their_students_and_shows_the_choice() {
    let presenter = opened_with(vec![
        student("Ana", "Centro"),
        student("Beto", "Jardim"),
        student("Caio", "Vila Nova"),
    ]);
    assert_eq!(location_filter(&presenter), LocationFilterDto::Any);

    presenter.choose_locations(locations(&["Jardim", "Centro"]));

    assert_eq!(listed_names(&presenter), ["Ana", "Beto"]);
    assert_eq!(
        location_filter(&presenter),
        LocationFilterDto::Chosen {
            locations: locations(&["Jardim", "Centro"])
        }
    );
}

#[test]
fn removing_a_location_keeps_the_other_chosen_ones() {
    let presenter = opened_with(vec![student("Ana", "Centro"), student("Beto", "Jardim")]);
    presenter.choose_locations(locations(&["Centro", "Jardim"]));

    presenter.remove_location("Centro");

    assert_eq!(listed_names(&presenter), ["Beto"]);
    assert_eq!(
        location_filter(&presenter),
        LocationFilterDto::Chosen {
            locations: locations(&["Jardim"])
        }
    );
}

#[test]
fn the_search_and_the_locations_apply_together_and_clear_apart() {
    let presenter = opened_with(vec![
        student("Ana", "Centro"),
        student("Beto", "Jardim"),
        student("Ana Lima", "Jardim"),
    ]);

    presenter.search("ana");
    presenter.choose_locations(locations(&["Jardim"]));
    assert_eq!(listed_names(&presenter), ["Ana Lima"]);

    presenter.clear_search();
    assert_eq!(listed_names(&presenter), ["Beto", "Ana Lima"]);
}

#[test]
fn when_nobody_matches_only_the_filters_that_are_set_are_named() {
    let presenter = opened_with(vec![student("Ana", "Centro")]);

    presenter.search("zzzz");
    assert_eq!(listing(&presenter), nobody_matches(Some("zzzz"), None));

    presenter.choose_locations(locations(&["Centro"]));
    assert_eq!(
        listing(&presenter),
        nobody_matches(Some("zzzz"), Some(&["Centro"]))
    );

    presenter.clear_search();
    presenter.choose_locations(locations(&["Jardim"]));
    assert_eq!(listing(&presenter), nobody_matches(None, Some(&["Jardim"])));
}

#[test]
fn clearing_the_filters_is_offered_while_one_is_set_and_lists_everyone() {
    let presenter = opened_with(vec![student("Ana", "Centro"), student("Beto", "Jardim")]);
    assert!(!is_filtering(&presenter));

    presenter.search("ana");
    assert!(is_filtering(&presenter));

    presenter.clear_search();
    presenter.choose_locations(locations(&["Centro"]));
    assert!(is_filtering(&presenter));

    presenter.search("ana");
    presenter.clear_filters();
    assert!(!is_filtering(&presenter));
    assert_eq!(presenter.searched_name(), "");
    assert_eq!(location_filter(&presenter), LocationFilterDto::Any);
    assert_eq!(listed_names(&presenter), ["Ana", "Beto"]);
}

#[test]
fn filters_are_ignored_unless_the_students_are_listed() {
    let filter_everything = |presenter: &RosterPresenter| {
        presenter.search("ana");
        presenter.choose_locations(locations(&["Centro"]));
        presenter.remove_location("Centro");
        presenter.clear_filters();
    };
    let (asked_for, asked) = mpsc::channel();
    let (answer, answers) = mpsc::channel();
    let answers = Mutex::new(answers);
    let presenter = presenter_over(move || {
        asked_for.send(()).unwrap();
        answers.lock().unwrap().recv().unwrap()
    });
    let states = states_of(&presenter);

    filter_everything(&presenter);
    thread::scope(|scope| {
        scope.spawn(|| presenter.open());
        asked.recv_timeout(Duration::from_secs(5)).unwrap();
        filter_everything(&presenter);
        answer
            .send(Err(StudentGatewayError::Transient {
                details: REASON.to_owned(),
            }))
            .unwrap();
    });
    filter_everything(&presenter);

    assert_eq!(
        states.try_iter().collect::<Vec<_>>(),
        [
            RosterState::Idle,
            RosterState::Loading,
            failure(ErrorKindDto::Network)
        ]
    );
}

#[test]
fn the_locations_chosen_before_still_apply_when_the_roster_opens() {
    let remembered = Arc::new(RememberedLocations::holding(&["Jardim"]));
    let presenter = opened_remembering(&remembered);

    assert_eq!(listed_names(&presenter), ["Beto"]);
    assert_eq!(
        location_filter(&presenter),
        LocationFilterDto::Chosen {
            locations: locations(&["Jardim"])
        }
    );
}

#[test]
fn every_change_to_the_chosen_locations_is_remembered_but_searches_are_not() {
    let remembered = Arc::new(RememberedLocations::holding(&[]));
    let presenter = opened_remembering(&remembered);

    presenter.search("ana");
    presenter.choose_locations(locations(&["Centro", "Jardim"]));
    presenter.remove_location("Centro");
    presenter.clear_search();
    presenter.clear_filters();

    assert_eq!(
        *remembered.saved.lock().unwrap(),
        [
            locations(&["Centro", "Jardim"]),
            locations(&["Jardim"]),
            Vec::new()
        ]
    );
}

#[test]
fn locations_that_cannot_be_remembered_still_filter() {
    let remembered = Arc::new(RememberedLocations {
        fails_to_save: true,
        ..RememberedLocations::holding(&[])
    });
    let presenter = opened_remembering(&remembered);

    presenter.choose_locations(locations(&["Centro"]));

    assert_eq!(listed_names(&presenter), ["Ana"]);
}

fn listed_instruments(positions: Vec<StudentPosition>) -> Vec<Option<InstrumentDto>> {
    listed_holding(positions)
        .into_iter()
        .map(|item| item.instrument)
        .collect()
}

fn listed_positions(positions: Vec<StudentPosition>) -> Vec<StudentPositionDto> {
    listed_holding(positions)
        .into_iter()
        .map(|item| item.position)
        .collect()
}

fn listed_holding(positions: Vec<StudentPosition>) -> Vec<StudentItemDto> {
    let students = positions.into_iter().map(|position| Student {
        position,
        ..student("Someone", "Somewhere")
    });
    listed(&opened_with(students.collect()))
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

/// Ana is in Centro and Beto in Jardim.
fn opened_remembering(remembered: &Arc<RememberedLocations>) -> RosterPresenter {
    let sam = FakeSam {
        students: || Ok(vec![student("Ana", "Centro"), student("Beto", "Jardim")]),
    };
    let presenter = RosterPresenter::new(
        RetrieveAllAvailableStudentsUseCase::new(Arc::new(sam)),
        remembered.clone(),
    );
    presenter.open();
    presenter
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

fn can_clear_search(presenter: &RosterPresenter) -> bool {
    matches!(
        presenter.states().current(),
        RosterState::Loaded {
            can_clear_search: true,
            ..
        }
    )
}

fn is_filtering(presenter: &RosterPresenter) -> bool {
    matches!(
        presenter.states().current(),
        RosterState::Loaded {
            is_filtering: true,
            ..
        }
    )
}

fn location_filter(presenter: &RosterPresenter) -> LocationFilterDto {
    let RosterState::Loaded {
        location_filter, ..
    } = presenter.states().current()
    else {
        panic!("the roster should be loaded");
    };
    location_filter
}

fn first_listed(presenter: &RosterPresenter) -> Option<String> {
    match listing(presenter) {
        RosterListingDto::Matches { students } => students.into_iter().next().map(|item| item.name),
        RosterListingDto::NoStudents | RosterListingDto::NoMatches { .. } => None,
    }
}

fn nobody_matches(searched_name: Option<&str>, chosen: Option<&[&str]>) -> RosterListingDto {
    RosterListingDto::NoMatches {
        searched_name: searched_name.map(str::to_owned),
        chosen_locations: chosen.map(locations),
    }
}

fn listed(presenter: &RosterPresenter) -> Vec<StudentItemDto> {
    let listing = listing(presenter);
    let RosterListingDto::Matches { students } = listing else {
        panic!("some students should be listed, got {listing:?}");
    };
    students
}

fn listing(presenter: &RosterPresenter) -> RosterListingDto {
    let state = presenter.states().current();
    let RosterState::Loaded { listing, .. } = state else {
        panic!("the roster should be loaded, got {state:?}");
    };
    listing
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
    RosterPresenter::new(
        RetrieveAllAvailableStudentsUseCase::new(Arc::new(FakeSam { students })),
        Arc::new(RememberedLocations::holding(&[])),
    )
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

struct RememberedLocations {
    from_before: Vec<String>,
    saved: Mutex<Vec<Vec<String>>>,
    fails_to_save: bool,
}

impl RememberedLocations {
    fn holding(names: &[&str]) -> Self {
        Self {
            from_before: locations(names),
            saved: Mutex::default(),
            fails_to_save: false,
        }
    }
}

impl ChosenLocationsGateway for RememberedLocations {
    fn load(&self) -> Vec<String> {
        self.from_before.clone()
    }

    fn save(&self, locations: &[String]) -> io::Result<()> {
        if self.fails_to_save {
            return Err(io::Error::other(REASON));
        }
        self.saved.lock().unwrap().push(locations.to_vec());
        Ok(())
    }
}

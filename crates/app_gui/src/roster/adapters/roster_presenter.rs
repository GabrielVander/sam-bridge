use std::collections::BTreeSet;
use std::io;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use lib_student::{RetrieveAllAvailableStudentsUseCase, Student};

use crate::errors::adapters::error_report::ErrorReportDto;
use crate::errors::adapters::panic_report::reporting_panics;
use crate::presentation::adapters::state_stream::StateStream;
use crate::roster::adapters::name_search::{NameSearch, SearchableName};
use crate::roster::adapters::roster_state::{
    LocationFilterDto, RosterListingDto, RosterState, StudentItemDto,
};

pub struct RosterPresenter {
    retrieve_students: RetrieveAllAvailableStudentsUseCase,
    chosen_locations: Arc<dyn ChosenLocationsStore>,
    roster: Mutex<Roster>,
    states: StateStream<RosterState>,
}

impl RosterPresenter {
    #[must_use]
    pub fn new(
        retrieve_students: RetrieveAllAvailableStudentsUseCase,
        chosen_locations: Arc<dyn ChosenLocationsStore>,
    ) -> Self {
        Self {
            retrieve_students,
            roster: Mutex::new(Roster {
                chosen_locations: chosen_locations.load(),
                ..Roster::default()
            }),
            chosen_locations,
            states: StateStream::starting_with(RosterState::Idle),
        }
    }

    pub const fn states(&self) -> &StateStream<RosterState> {
        &self.states
    }

    pub fn open(&self) {
        if self
            .states
            .emit_if(|shown| *shown == RosterState::Idle, RosterState::Loading)
        {
            self.finish_loading();
        }
    }

    pub fn load(&self) {
        self.start_loading();
        self.finish_loading();
    }

    pub fn search(&self, name: &str) {
        self.change_filters(|roster| name.clone_into(&mut roster.searched_name));
    }

    pub fn clear_search(&self) {
        self.search("");
    }

    pub fn choose_locations(&self, locations: Vec<String>) {
        self.change_locations(|roster| roster.chosen_locations = locations);
    }

    pub fn remove_location(&self, location: &str) {
        self.change_locations(|roster| roster.chosen_locations.retain(|chosen| chosen != location));
    }

    pub fn clear_filters(&self) {
        self.change_locations(|roster| {
            roster.searched_name.clear();
            roster.chosen_locations.clear();
        });
    }

    pub fn searched_name(&self) -> String {
        self.roster().searched_name.clone()
    }

    fn change_locations(&self, change: impl FnOnce(&mut Roster)) {
        self.change_filters(|roster| {
            change(roster);
            // Best effort: the filter applies even when it cannot be remembered.
            let _ = self.chosen_locations.save(&roster.chosen_locations);
        });
    }

    fn change_filters(&self, change: impl FnOnce(&mut Roster)) {
        let mut roster = self.roster();

        if self
            .states
            .shows(|state| matches!(state, RosterState::Loaded { .. }))
        {
            change(&mut roster);
            self.states.emit(roster.shown());
        }
    }

    // The roster is locked so that no filter changes between reading the state and this.
    fn start_loading(&self) {
        let _roster = self.roster();

        self.states.emit(RosterState::Loading);
    }

    fn finish_loading(&self) {
        let retrieved = self.retrieve();
        let mut roster = self.roster();

        self.states.emit(match retrieved {
            Ok(students) => {
                roster.students = students.into_iter().map(ListedStudent::from).collect();
                roster.shown()
            }
            Err(report) => RosterState::Failure { report },
        });
    }

    fn retrieve(&self) -> Result<Vec<Student>, ErrorReportDto> {
        reporting_panics(|| self.retrieve_students.execute())?.map_err(ErrorReportDto::from)
    }

    fn roster(&self) -> MutexGuard<'_, Roster> {
        self.roster.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Where the locations chosen last are kept between runs of the app.
pub trait ChosenLocationsStore: Send + Sync {
    fn load(&self) -> Vec<String>;

    fn save(&self, locations: &[String]) -> io::Result<()>;
}

#[derive(Default)]
struct Roster {
    students: Vec<ListedStudent>,
    searched_name: String,
    chosen_locations: Vec<String>,
}

impl Roster {
    fn shown(&self) -> RosterState {
        RosterState::Loaded {
            listing: self.listing(),
            available_locations: self.available_locations(),
            location_filter: self.location_filter(),
            can_clear_search: !self.searched_name.is_empty(),
            is_filtering: !self.searched_name.is_empty() || !self.chosen_locations.is_empty(),
        }
    }

    fn listing(&self) -> RosterListingDto {
        if self.students.is_empty() {
            return RosterListingDto::NoStudents;
        }
        let students = self.matching();
        if students.is_empty() {
            return RosterListingDto::NoMatches {
                searched_name: Some(self.searched_name.clone()).filter(|name| !name.is_empty()),
                chosen_locations: Some(self.chosen_locations.clone())
                    .filter(|locations| !locations.is_empty()),
            };
        }
        RosterListingDto::Matches { students }
    }

    fn available_locations(&self) -> Vec<String> {
        let locations: BTreeSet<&String> = self
            .students
            .iter()
            .map(|student| &student.item.location)
            .filter(|location| !location.is_empty())
            .collect();

        locations.into_iter().cloned().collect()
    }

    fn location_filter(&self) -> LocationFilterDto {
        if self.chosen_locations.is_empty() {
            return LocationFilterDto::Any;
        }
        LocationFilterDto::Chosen {
            locations: self.chosen_locations.clone(),
        }
    }

    fn matching(&self) -> Vec<StudentItemDto> {
        let search = NameSearch::for_query(&self.searched_name);

        let (mut matching, others): (Vec<_>, Vec<_>) = self
            .students
            .iter()
            .filter(|student| self.is_in_a_chosen_location(student))
            .partition(|student| search.is_part_of(&student.name));
        matching.extend(
            others
                .into_iter()
                .filter(|student| search.is_nearly_part_of(&student.name)),
        );

        matching
            .into_iter()
            .map(|student| student.item.clone())
            .collect()
    }

    fn is_in_a_chosen_location(&self, student: &ListedStudent) -> bool {
        self.chosen_locations.is_empty() || self.chosen_locations.contains(&student.item.location)
    }
}

struct ListedStudent {
    name: SearchableName,
    item: StudentItemDto,
}

impl From<Student> for ListedStudent {
    fn from(student: Student) -> Self {
        Self {
            name: SearchableName::of(&student.name),
            item: student.into(),
        }
    }
}

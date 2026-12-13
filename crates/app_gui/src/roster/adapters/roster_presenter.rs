use lib_student::{RetrieveAllAvailableStudentsUseCase, Student};

use crate::errors::adapters::error_report::ErrorReportDto;
use crate::errors::adapters::panic_report::reporting_panics;
use crate::presentation::adapters::state_stream::StateStream;
use crate::roster::adapters::roster_state::{
    LocationFilterDto, RosterListingDto, RosterState, StudentItemDto,
};

pub struct RosterPresenter {
    retrieve_students: RetrieveAllAvailableStudentsUseCase,
    states: StateStream<RosterState>,
}

impl RosterPresenter {
    #[must_use]
    pub fn new(retrieve_students: RetrieveAllAvailableStudentsUseCase) -> Self {
        Self {
            retrieve_students,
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
        self.states.emit(RosterState::Loading);
        self.finish_loading();
    }

    fn finish_loading(&self) {
        self.states.emit(match self.retrieve() {
            Ok(students) => RosterState::Loaded {
                listing: listing_of(students),
                available_locations: Vec::new(),
                location_filter: LocationFilterDto::Any,
                can_clear_search: false,
                is_filtering: false,
            },
            Err(report) => RosterState::Failure { report },
        });
    }

    fn retrieve(&self) -> Result<Vec<Student>, ErrorReportDto> {
        reporting_panics(|| self.retrieve_students.execute())?.map_err(ErrorReportDto::from)
    }
}

fn listing_of(students: Vec<Student>) -> RosterListingDto {
    if students.is_empty() {
        return RosterListingDto::NoStudents;
    }
    RosterListingDto::Matches {
        students: students.into_iter().map(StudentItemDto::from).collect(),
    }
}

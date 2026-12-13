use lib_student::{Student, StudentPosition};

use crate::errors::adapters::error_report::ErrorReportDto;
use crate::roster::adapters::student::{InstrumentDto, StudentPositionDto};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RosterState {
    Idle,
    Loading,
    Loaded {
        listing: RosterListingDto,
        available_locations: Vec<String>,
        location_filter: LocationFilterDto,
        can_clear_search: bool,
        is_filtering: bool,
    },
    Failure {
        report: ErrorReportDto,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RosterListingDto {
    NoStudents,
    NoMatches {
        searched_name: Option<String>,
        chosen_locations: Option<Vec<String>>,
    },
    Matches {
        students: Vec<StudentItemDto>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StudentItemDto {
    pub id: String,
    pub name: String,
    pub initial: String,
    pub location: String,
    pub position: StudentPositionDto,
    pub instrument: Option<InstrumentDto>,
    pub can_open: bool,
}

impl From<Student> for StudentItemDto {
    fn from(student: Student) -> Self {
        let id: String = student.id.as_str().to_owned();

        Self {
            can_open: !id.is_empty(),
            id,
            initial: initial_of(&student.name),
            name: student.name,
            location: student.location,
            instrument: instrument_of(&student.position),
            position: student.position.into(),
        }
    }
}

fn initial_of(name: &str) -> String {
    name.chars()
        .next()
        .map_or_else(|| "?".to_owned(), |first| first.to_uppercase().collect())
}

fn instrument_of(position: &StudentPosition) -> Option<InstrumentDto> {
    match position {
        StudentPosition::Musician { instrument, .. } => instrument.clone().map(InstrumentDto::from),
        StudentPosition::Organist { .. }
        | StudentPosition::GemSecretary
        | StudentPosition::Unknown(_) => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocationFilterDto {
    Any,
    Chosen { locations: Vec<String> },
}

use std::sync::Arc;

use lib_student::gateway_failure::FailureKind;
use lib_student::musician::StudentId;
use lib_student::roster::{
    Location, OrganistLevel, Student, StudentGateway, StudentGatewayError, StudentPosition,
};

use crate::portal::adapters::diagnostics::error_chain;
use crate::portal::adapters::musician_vocabulary::{
    MUSICIAN_ROLE, parse_instrument, parse_musician_level,
};
use crate::portal::adapters::sam_client::SamClient;
use crate::portal::adapters::sam_pages::SamStudent;

const LOCATION_SEPARATOR: &str = " | ";

pub struct StudentGatewaySamImpl {
    client: Arc<dyn SamClient>,
}

impl StudentGatewaySamImpl {
    pub fn new(client: Arc<dyn SamClient>) -> Self {
        Self { client }
    }
}

impl StudentGateway for StudentGatewaySamImpl {
    fn get_available_records(&self) -> Result<Vec<Student>, StudentGatewayError> {
        let sam_students: Vec<SamStudent> = self.client.students().map_err(|error| {
            StudentGatewayError::UnableToPerformOperation {
                kind: FailureKind::from(&error),
                details: error_chain(&error),
            }
        })?;

        Ok(sam_students.into_iter().map(Student::from).collect())
    }
}

impl From<SamStudent> for Student {
    fn from(sam_student: SamStudent) -> Self {
        let position: StudentPosition = parse_position(
            &sam_student.role,
            &sam_student.level,
            &sam_student.instrument,
        );
        let location: Location = parse_location(&sam_student.location);

        Self {
            id: StudentId::new(sam_student.id),
            name: sam_student.name,
            position,
            location,
        }
    }
}

fn parse_location(raw: &str) -> Location {
    let description: String = clean_location(raw);
    let (congregation, municipality): (&str, &str) = description
        .split_once(LOCATION_SEPARATOR)
        .map_or((description.as_str(), ""), |(congregation, region)| {
            (congregation, municipality_of(region))
        });

    Location {
        congregation: congregation.to_owned(),
        municipality: municipality.to_owned(),
        description,
    }
}

// A region reads COUNTRY-STATE-ADMINISTRATION-MUNICIPALITY, and municipalities can hold hyphens.
fn municipality_of(region: &str) -> &str {
    region.splitn(4, '-').nth(3).unwrap_or_default()
}

fn clean_location(raw: &str) -> String {
    let mut without_tags: String = String::with_capacity(raw.len());
    let mut inside_tag: bool = false;

    for character in raw.chars() {
        match character {
            '<' => inside_tag = true,
            '>' => inside_tag = false,
            _ if !inside_tag => without_tags.push(character),
            _ => {}
        }
    }

    without_tags
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn parse_position(role: &str, level: &str, instrument: &str) -> StudentPosition {
    match role {
        MUSICIAN_ROLE => StudentPosition::Musician {
            level: parse_musician_level(level),
            instrument: parse_instrument(instrument),
        },
        "ORGANISTA" => StudentPosition::Organist {
            level: parse_organist_level(level),
        },
        "SECRETÁRIO DO GEM" => StudentPosition::GemSecretary,
        other => StudentPosition::Unknown(other.to_owned()),
    }
}

fn parse_organist_level(level: &str) -> OrganistLevel {
    match level {
        "CANDIDATO(A)" => OrganistLevel::Candidate,
        "ENSAIO" => OrganistLevel::Practice,
        "RJM" => OrganistLevel::YouthService,
        "CULTO OFICIAL" => OrganistLevel::OfficialService,
        "RJM / MEIA HORA" => OrganistLevel::YouthServiceHalfHour,
        other => OrganistLevel::Unknown(other.to_owned()),
    }
}

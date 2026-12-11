use std::sync::Arc;

use lib_student::{
    OrganistLevel, Student, StudentGateway, StudentGatewayError, StudentId, StudentPosition,
};

use crate::portal::adapters::diagnostics::error_chain;
use crate::portal::adapters::musician_vocabulary::{
    MUSICIAN_ROLE, parse_instrument, parse_musician_level,
};
use crate::portal::adapters::sam_client::{SamClient, SamClientError};
use crate::portal::adapters::sam_pages::SamStudent;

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
        let sam_students: Vec<SamStudent> = self.client.students()?;

        Ok(sam_students.into_iter().map(Student::from).collect())
    }
}

impl From<SamClientError> for StudentGatewayError {
    fn from(error: SamClientError) -> Self {
        let details: String = error_chain(&error);

        match error {
            SamClientError::RequestError { .. } => Self::Transient { details },
            SamClientError::UnexpectedResponse { .. } => Self::UnexpectedResponse { details },
            SamClientError::SessionExpired => Self::SessionExpired { details },
        }
    }
}

impl From<SamStudent> for Student {
    fn from(sam_student: SamStudent) -> Self {
        let position: StudentPosition = parse_position(
            &sam_student.role,
            &sam_student.level,
            &sam_student.instrument,
        );
        let location: String = clean_location(&sam_student.location);

        Self {
            id: StudentId::new(sam_student.id),
            name: sam_student.name,
            position,
            location,
        }
    }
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

use std::sync::Arc;

use lib_student::{
    Instrument, MusicianLevel, Student, StudentGateway, StudentLessonsGateway, StudentPosition,
};
use lib_test_request::{
    MusicianStage, StudentId, StudentRecord, StudentRecordGateway, StudentRecordGatewayError,
};

pub struct StudentRecordFromSam {
    students: Arc<dyn StudentGateway>,
    lessons: Arc<dyn StudentLessonsGateway>,
}

impl StudentRecordFromSam {
    #[must_use]
    pub fn new(students: Arc<dyn StudentGateway>, lessons: Arc<dyn StudentLessonsGateway>) -> Self {
        Self { students, lessons }
    }
}

impl StudentRecordGateway for StudentRecordFromSam {
    fn record_of(&self, student: &StudentId) -> Result<StudentRecord, StudentRecordGatewayError> {
        let _ = &self.lessons;
        let listed: Student = self
            .students
            .get_available_records()
            .map_err(|_| StudentRecordGatewayError::UnexpectedResponse {
                details: String::new(),
            })?
            .into_iter()
            .find(|listed| listed.id.as_str() == student.as_str())
            .ok_or_else(|| StudentRecordGatewayError::UnexpectedResponse {
                details: String::new(),
            })?;

        Ok(StudentRecord {
            name: listed.name,
            congregation: listed.location,
            stage: stage_of(&listed.position),
            instrument: instrument_of(&listed.position),
            method: None,
        })
    }
}

const fn stage_of(position: &StudentPosition) -> MusicianStage {
    match position {
        StudentPosition::Musician { level, .. } => match level {
            MusicianLevel::Candidate | MusicianLevel::Practice => {
                MusicianStage::PreparingForYouthMeeting
            }
            MusicianLevel::YouthService | MusicianLevel::YouthServicePractice => {
                MusicianStage::PlaysInYouthMeeting
            }
            MusicianLevel::OfficialService | MusicianLevel::Officialized => {
                MusicianStage::PlaysInOfficialService
            }
            MusicianLevel::Unknown(_) => MusicianStage::Unknown,
        },
        StudentPosition::Organist { .. }
        | StudentPosition::GemSecretary
        | StudentPosition::Unknown(_) => MusicianStage::Unknown,
    }
}

// The form is always in Portuguese, whatever the language of the app.
fn instrument_of(position: &StudentPosition) -> Option<String> {
    match position {
        StudentPosition::Musician {
            instrument: Some(instrument),
            ..
        } => Some(portuguese_name_of(instrument).to_owned()),
        _ => None,
    }
}

fn portuguese_name_of(instrument: &Instrument) -> &str {
    match instrument {
        Instrument::Violin => "Violino",
        Instrument::Viola => "Viola",
        Instrument::Cello => "Violoncelo",
        Instrument::Flute => "Flauta",
        Instrument::Oboe => "Oboé",
        Instrument::Bassoon => "Fagote",
        Instrument::Clarinet => "Clarinete",
        Instrument::AltoClarinet => "Clarinete alto",
        Instrument::BassClarinet => "Clarinete baixo",
        Instrument::AltoSaxophone => "Saxofone alto",
        Instrument::CurvedSopranoSaxophone => "Saxofone soprano curvo",
        Instrument::StraightSopranoSaxophone => "Saxofone soprano reto",
        Instrument::TenorSaxophone => "Saxofone tenor",
        Instrument::Trumpet => "Trompete",
        Instrument::Cornet => "Cornet",
        Instrument::Flugelhorn => "Flugelhorn",
        Instrument::FrenchHorn => "Trompa",
        Instrument::Trombone => "Trombone",
        Instrument::Euphonium => "Euphonium",
        Instrument::Tuba => "Tuba",
        Instrument::EnglishHorn => "Corne inglês",
        Instrument::ContraltoViolin => "Violino contralto",
        Instrument::Unknown(spelled_by_sam) => spelled_by_sam,
    }
}

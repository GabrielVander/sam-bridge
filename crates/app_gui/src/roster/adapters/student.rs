use lib_student::{Instrument, MusicianLevel, OrganistLevel, StudentPosition};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StudentPositionDto {
    Candidate,
    Practice,
    YouthService,
    OfficialService,
    Officialized,
    YouthServiceHalfHour,
    YouthServicePractice,
    GemSecretary,
    Invalid { raw: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstrumentDto {
    Violin,
    Viola,
    Cello,
    Flute,
    Oboe,
    Bassoon,
    Clarinet,
    AltoClarinet,
    BassClarinet,
    AltoSaxophone,
    CurvedSopranoSaxophone,
    StraightSopranoSaxophone,
    TenorSaxophone,
    Trumpet,
    Cornet,
    Flugelhorn,
    FrenchHorn,
    Trombone,
    Euphonium,
    Tuba,
    EnglishHorn,
    ContraltoViolin,
    Unknown { raw: String },
}

impl From<StudentPosition> for StudentPositionDto {
    fn from(position: StudentPosition) -> Self {
        match position {
            StudentPosition::Musician { level, .. } => level.into(),
            StudentPosition::Organist { level } => level.into(),
            StudentPosition::GemSecretary => Self::GemSecretary,
            StudentPosition::Unknown(raw) => Self::Invalid { raw },
        }
    }
}

impl From<MusicianLevel> for StudentPositionDto {
    fn from(level: MusicianLevel) -> Self {
        match level {
            MusicianLevel::Candidate => Self::Candidate,
            MusicianLevel::Practice => Self::Practice,
            MusicianLevel::YouthService => Self::YouthService,
            MusicianLevel::YouthServicePractice => Self::YouthServicePractice,
            MusicianLevel::OfficialService => Self::OfficialService,
            MusicianLevel::Officialized => Self::Officialized,
            MusicianLevel::Unknown(raw) => Self::Invalid { raw },
        }
    }
}

impl From<OrganistLevel> for StudentPositionDto {
    fn from(level: OrganistLevel) -> Self {
        match level {
            OrganistLevel::Candidate => Self::Candidate,
            OrganistLevel::Practice => Self::Practice,
            OrganistLevel::YouthService => Self::YouthService,
            OrganistLevel::OfficialService => Self::OfficialService,
            OrganistLevel::YouthServiceHalfHour => Self::YouthServiceHalfHour,
            OrganistLevel::Unknown(raw) => Self::Invalid { raw },
        }
    }
}

impl From<Instrument> for InstrumentDto {
    fn from(instrument: Instrument) -> Self {
        match instrument {
            Instrument::Violin => Self::Violin,
            Instrument::Viola => Self::Viola,
            Instrument::Cello => Self::Cello,
            Instrument::Flute => Self::Flute,
            Instrument::Oboe => Self::Oboe,
            Instrument::Bassoon => Self::Bassoon,
            Instrument::Clarinet => Self::Clarinet,
            Instrument::AltoClarinet => Self::AltoClarinet,
            Instrument::BassClarinet => Self::BassClarinet,
            Instrument::AltoSaxophone => Self::AltoSaxophone,
            Instrument::CurvedSopranoSaxophone => Self::CurvedSopranoSaxophone,
            Instrument::StraightSopranoSaxophone => Self::StraightSopranoSaxophone,
            Instrument::TenorSaxophone => Self::TenorSaxophone,
            Instrument::Trumpet => Self::Trumpet,
            Instrument::Cornet => Self::Cornet,
            Instrument::Flugelhorn => Self::Flugelhorn,
            Instrument::FrenchHorn => Self::FrenchHorn,
            Instrument::Trombone => Self::Trombone,
            Instrument::Euphonium => Self::Euphonium,
            Instrument::Tuba => Self::Tuba,
            Instrument::EnglishHorn => Self::EnglishHorn,
            Instrument::ContraltoViolin => Self::ContraltoViolin,
            Instrument::Unknown(raw) => Self::Unknown { raw },
        }
    }
}

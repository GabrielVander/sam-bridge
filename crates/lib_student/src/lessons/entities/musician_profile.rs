use crate::musician::{Instrument, MusicianLevel};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StudentProfile {
    Musician(MusicianProfile),
    NotAMusician,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MusicianProfile {
    pub level: MusicianLevel,
    pub instrument: Option<Instrument>,
}

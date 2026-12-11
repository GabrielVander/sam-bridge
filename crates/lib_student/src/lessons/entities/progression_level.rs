use crate::musician::MusicianLevel;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ProgressionLevel {
    Candidate,
    Practice,
    YouthService,
    OfficialService,
    Officialized,
}

impl ProgressionLevel {
    pub const ASCENDING: [Self; 5] = [
        Self::Candidate,
        Self::Practice,
        Self::YouthService,
        Self::OfficialService,
        Self::Officialized,
    ];

    pub(crate) fn reached_at(level: MusicianLevel) -> Result<Self, String> {
        match level {
            MusicianLevel::Candidate => Ok(Self::Candidate),
            MusicianLevel::Practice => Ok(Self::Practice),
            MusicianLevel::YouthService | MusicianLevel::YouthServicePractice => {
                Ok(Self::YouthService)
            }
            MusicianLevel::OfficialService => Ok(Self::OfficialService),
            MusicianLevel::Officialized => Ok(Self::Officialized),
            MusicianLevel::Unknown(raw) => Err(raw),
        }
    }
}

use crate::form::RequestKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MusicianStage {
    PreparingForYouthMeeting,
    PlaysInYouthMeeting,
    PlaysInOfficialService,
    Unknown,
}

impl MusicianStage {
    pub(crate) const fn next_request_kind(self) -> Option<RequestKind> {
        match self {
            Self::PreparingForYouthMeeting => Some(RequestKind::YouthMeeting),
            Self::PlaysInYouthMeeting | Self::PlaysInOfficialService | Self::Unknown => None,
        }
    }
}

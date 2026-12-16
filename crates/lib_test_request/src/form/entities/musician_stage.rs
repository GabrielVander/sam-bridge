use crate::form::RequestKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MusicianStage {
    PreparingForYouthMeeting,
    PlaysInYouthMeeting,
    PlaysInOfficialService,
    Unknown,
}

impl MusicianStage {
    pub(crate) fn next_request_kind(self, instrument: Option<&str>) -> Option<RequestKind> {
        match self {
            Self::PreparingForYouthMeeting => Some(RequestKind::YouthMeeting),
            Self::PlaysInYouthMeeting => Some(RequestKind::OfficialService),
            Self::PlaysInOfficialService => Some(RequestKind::InstrumentChange {
                from: instrument.unwrap_or_default().to_owned(),
                to: String::new(),
            }),
            Self::Unknown => None,
        }
    }
}

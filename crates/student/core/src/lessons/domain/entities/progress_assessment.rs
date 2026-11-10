use crate::lessons::domain::entities::ProgressionLevel;
use crate::musician::domain::entities::Instrument;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq)]
pub struct ProgressAssessment {
    pub checkpoints: Vec<Checkpoint>,
    pub msa_relative_percent: f64,
    pub method_relative_percent: f64,
    pub combined_percent: f64,
    pub overall_checkpoint_percent: f64,
    pub next_level: Option<ProgressionLevel>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checkpoint {
    pub level: ProgressionLevel,
    pub status: CheckpointStatus,
    pub requirement: RequirementStatus,
}

impl Checkpoint {
    #[must_use]
    pub fn is_achieved(&self) -> bool {
        self.status == CheckpointStatus::Achieved
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckpointStatus {
    Achieved,
    ReadyForExam,
    Pending,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequirementStatus {
    pub msa_met: bool,
    pub method_met: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AssessError {
    #[error("unrecognized musician level {0:?}")]
    UnknownLevel(String),
    #[error("no published test requirements for {0:?}")]
    UnpublishedRequirements(Instrument),
}

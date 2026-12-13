use lib_student::{AssessStudentProgressError, ProgressOutcome};

use crate::errors::adapters::error_report::ErrorReportDto;

#[derive(Debug, Clone, PartialEq)]
pub enum AssessStudentProgressOutcomeDto {
    Success { assessment: ProgressAssessmentDto },
    NoInstrumentAssigned,
    UnknownLevel { raw_level: String },
    NotAMusician,
    Failure { report: ErrorReportDto },
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProgressAssessmentDto {
    pub checkpoints: Vec<CheckpointDto>,
    pub msa_relative_percent: f64,
    pub method_relative_percent: f64,
    pub next_level: Option<ProgressionLevelDto>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckpointDto {
    pub level: ProgressionLevelDto,
    pub status: CheckpointStatusDto,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProgressionLevelDto {
    Candidate,
    Practice,
    YouthService,
    OfficialService,
    Officialized,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckpointStatusDto {
    Achieved,
    ReadyForExam,
    Pending,
}

impl From<Result<ProgressOutcome, AssessStudentProgressError>> for AssessStudentProgressOutcomeDto {
    fn from(result: Result<ProgressOutcome, AssessStudentProgressError>) -> Self {
        match result {
            Ok(ProgressOutcome::Assessed(assessment)) => Self::Success {
                assessment: assessment.into(),
            },
            Ok(ProgressOutcome::NoInstrumentAssigned) => Self::NoInstrumentAssigned,
            Ok(ProgressOutcome::UnknownLevel(raw_level)) => Self::UnknownLevel { raw_level },
            Ok(ProgressOutcome::NotAMusician) => Self::NotAMusician,
            Err(error) => Self::Failure {
                report: error.into(),
            },
        }
    }
}

impl From<lib_student::ProgressAssessment> for ProgressAssessmentDto {
    fn from(assessment: lib_student::ProgressAssessment) -> Self {
        Self {
            checkpoints: assessment
                .checkpoints
                .into_iter()
                .map(CheckpointDto::from)
                .collect(),
            msa_relative_percent: assessment.msa_relative_percent,
            method_relative_percent: assessment.method_relative_percent,
            next_level: assessment.next_level.map(ProgressionLevelDto::from),
        }
    }
}

impl From<lib_student::Checkpoint> for CheckpointDto {
    fn from(checkpoint: lib_student::Checkpoint) -> Self {
        Self {
            level: checkpoint.level.into(),
            status: checkpoint.status.into(),
        }
    }
}

impl From<lib_student::ProgressionLevel> for ProgressionLevelDto {
    fn from(level: lib_student::ProgressionLevel) -> Self {
        match level {
            lib_student::ProgressionLevel::Candidate => Self::Candidate,
            lib_student::ProgressionLevel::Practice => Self::Practice,
            lib_student::ProgressionLevel::YouthService => Self::YouthService,
            lib_student::ProgressionLevel::OfficialService => Self::OfficialService,
            lib_student::ProgressionLevel::Officialized => Self::Officialized,
        }
    }
}

impl From<lib_student::CheckpointStatus> for CheckpointStatusDto {
    fn from(status: lib_student::CheckpointStatus) -> Self {
        match status {
            lib_student::CheckpointStatus::Achieved => Self::Achieved,
            lib_student::CheckpointStatus::ReadyForExam => Self::ReadyForExam,
            lib_student::CheckpointStatus::Pending => Self::Pending,
        }
    }
}

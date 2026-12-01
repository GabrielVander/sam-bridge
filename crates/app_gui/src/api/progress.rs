use lib_student::lessons as student_lessons;
use lib_student::lessons::{AssessStudentProgressError, MusicianProfileGatewayError};

use crate::api::error_report::ErrorReportDto;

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
    pub combined_percent: f64,
    pub overall_checkpoint_percent: f64,
    pub next_level: Option<ProgressionLevelDto>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckpointDto {
    pub level: ProgressionLevelDto,
    pub status: CheckpointStatusDto,
    pub requirement: RequirementStatusDto,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequirementStatusDto {
    pub msa_met: bool,
    pub method_met: bool,
}

impl From<Result<student_lessons::ProgressAssessment, AssessStudentProgressError>>
    for AssessStudentProgressOutcomeDto
{
    fn from(
        result: Result<student_lessons::ProgressAssessment, AssessStudentProgressError>,
    ) -> Self {
        match result {
            Ok(assessment) => Self::Success {
                assessment: assessment.into(),
            },
            Err(AssessStudentProgressError::NoInstrumentAssigned) => Self::NoInstrumentAssigned,
            Err(AssessStudentProgressError::Assessment(
                student_lessons::AssessError::UnknownLevel(raw),
            )) => Self::UnknownLevel { raw_level: raw },
            Err(AssessStudentProgressError::Profile(MusicianProfileGatewayError::NotAMusician)) => {
                Self::NotAMusician
            }
            Err(error) => Self::Failure {
                report: error.into(),
            },
        }
    }
}

impl From<student_lessons::ProgressAssessment> for ProgressAssessmentDto {
    fn from(assessment: student_lessons::ProgressAssessment) -> Self {
        Self {
            checkpoints: assessment
                .checkpoints
                .into_iter()
                .map(CheckpointDto::from)
                .collect(),
            msa_relative_percent: assessment.msa_relative_percent,
            method_relative_percent: assessment.method_relative_percent,
            combined_percent: assessment.combined_percent,
            overall_checkpoint_percent: assessment.overall_checkpoint_percent,
            next_level: assessment.next_level.map(ProgressionLevelDto::from),
        }
    }
}

impl From<student_lessons::Checkpoint> for CheckpointDto {
    fn from(checkpoint: student_lessons::Checkpoint) -> Self {
        Self {
            level: checkpoint.level.into(),
            status: checkpoint.status.into(),
            requirement: RequirementStatusDto {
                msa_met: checkpoint.requirement.msa_met,
                method_met: checkpoint.requirement.method_met,
            },
        }
    }
}

impl From<student_lessons::ProgressionLevel> for ProgressionLevelDto {
    fn from(level: student_lessons::ProgressionLevel) -> Self {
        match level {
            student_lessons::ProgressionLevel::Candidate => Self::Candidate,
            student_lessons::ProgressionLevel::Practice => Self::Practice,
            student_lessons::ProgressionLevel::YouthService => Self::YouthService,
            student_lessons::ProgressionLevel::OfficialService => Self::OfficialService,
            student_lessons::ProgressionLevel::Officialized => Self::Officialized,
        }
    }
}

impl From<student_lessons::CheckpointStatus> for CheckpointStatusDto {
    fn from(status: student_lessons::CheckpointStatus) -> Self {
        match status {
            student_lessons::CheckpointStatus::Achieved => Self::Achieved,
            student_lessons::CheckpointStatus::ReadyForExam => Self::ReadyForExam,
            student_lessons::CheckpointStatus::Pending => Self::Pending,
        }
    }
}

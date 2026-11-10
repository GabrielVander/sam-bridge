use crate::lessons::domain::entities::{
    InstrumentRequirements, Lesson, MethodAlternative, MethodBook, MethodComponent,
    MethodMilestone, ProgressionLevel, Range, TestRequirement,
};
use crate::musician::domain::entities::{Instrument, MusicianLevel};
use thiserror::Error;

pub fn assess(
    assigned_level: &MusicianLevel,
    instrument: Instrument,
    msa_lessons: &[Lesson],
    method_lessons: &[Lesson],
) -> Result<ProgressAssessment, AssessError> {
    let assigned_level: ProgressionLevel = progression_level_of(assigned_level)?;
    let catalog: InstrumentRequirements = InstrumentRequirements::for_instrument(&instrument)
        .ok_or(AssessError::UnpublishedRequirements(instrument))?;
    let recorded: RecordedProgress = RecordedProgress::from_lessons(msa_lessons, method_lessons);

    let checkpoints: Vec<Checkpoint> = ProgressionLevel::ASCENDING
        .into_iter()
        .map(|level| build_checkpoint(assigned_level, level, &catalog, &recorded))
        .collect();
    let next_exam: ExamProgress = progress_towards_next_exam(&checkpoints, &catalog, &recorded);
    let overall_checkpoint_percent: f64 =
        overall_checkpoint_percent(&checkpoints, next_exam.combined_percent);

    Ok(ProgressAssessment {
        checkpoints,
        msa_relative_percent: next_exam.msa_percent,
        method_relative_percent: next_exam.method_percent,
        combined_percent: next_exam.combined_percent,
        overall_checkpoint_percent,
        next_level: next_exam.level,
    })
}

fn progression_level_of(level: &MusicianLevel) -> Result<ProgressionLevel, AssessError> {
    match level {
        MusicianLevel::Candidate => Ok(ProgressionLevel::Candidate),
        MusicianLevel::Practice => Ok(ProgressionLevel::Practice),
        MusicianLevel::YouthService | MusicianLevel::YouthServicePractice => {
            Ok(ProgressionLevel::YouthService)
        }
        MusicianLevel::OfficialService => Ok(ProgressionLevel::OfficialService),
        MusicianLevel::Officialized => Ok(ProgressionLevel::Officialized),
        MusicianLevel::Unknown(raw) => Err(AssessError::UnknownLevel(raw.clone())),
    }
}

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

struct RecordedProgress<'a> {
    theory_phase: f64,
    method_lessons: &'a [Lesson],
}

impl<'a> RecordedProgress<'a> {
    fn from_lessons(msa_lessons: &[Lesson], method_lessons: &'a [Lesson]) -> Self {
        Self {
            theory_phase: highest(msa_lessons.iter().map(|lesson| &lesson.phase)),
            method_lessons,
        }
    }

    fn highest_page_in(&self, book: MethodBook) -> f64 {
        highest(self.lessons_in(book).map(|lesson| &lesson.page))
    }

    fn highest_lesson_in(&self, book: MethodBook) -> f64 {
        highest(self.lessons_in(book).map(|lesson| &lesson.lesson))
    }

    fn highest_phase_in(&self, book: MethodBook) -> f64 {
        highest(self.lessons_in(book).map(|lesson| &lesson.phase))
    }

    fn lessons_in(&self, book: MethodBook) -> impl Iterator<Item = &Lesson> {
        self.method_lessons
            .iter()
            .filter(move |lesson| lesson.method_books.contains(&book))
    }
}

fn highest<'a>(ranges: impl Iterator<Item = &'a Option<Range>>) -> f64 {
    ranges
        .flatten()
        .flat_map(|range| [range.from.trim(), range.to.trim()])
        .filter_map(|value| value.parse::<f64>().ok())
        .fold(0.0_f64, f64::max)
}

fn build_checkpoint(
    assigned_level: ProgressionLevel,
    level: ProgressionLevel,
    catalog: &InstrumentRequirements,
    recorded: &RecordedProgress,
) -> Checkpoint {
    let achieved: bool = assigned_level >= level;

    let Some(requirement) = catalog.requirement_for(level) else {
        return Checkpoint {
            level,
            status: checkpoint_status(achieved, false),
            requirement: RequirementStatus {
                msa_met: true,
                method_met: true,
            },
        };
    };

    let msa_met: bool = measure_theory(requirement, recorded).met;
    let method_met: bool = measure_method(requirement, recorded).met;

    Checkpoint {
        level,
        status: checkpoint_status(achieved, msa_met && method_met),
        requirement: RequirementStatus {
            msa_met,
            method_met,
        },
    }
}

const fn checkpoint_status(achieved: bool, requirement_met: bool) -> CheckpointStatus {
    match (achieved, requirement_met) {
        (true, _) => CheckpointStatus::Achieved,
        (false, true) => CheckpointStatus::ReadyForExam,
        (false, false) => CheckpointStatus::Pending,
    }
}

fn measure_theory(requirement: &TestRequirement, recorded: &RecordedProgress) -> Measurement {
    Measurement::against(recorded.theory_phase, requirement.theory.msa_phase)
}

fn measure_method(requirement: &TestRequirement, recorded: &RecordedProgress) -> Measurement {
    let alternatives: Vec<Measurement> = requirement
        .method_alternatives
        .iter()
        .map(|alternative| measure_alternative(alternative, recorded))
        .collect();

    Measurement {
        percent: alternatives
            .iter()
            .map(|alternative| alternative.percent)
            .fold(0.0, f64::max),
        met: alternatives.iter().any(|alternative| alternative.met),
    }
}

fn measure_alternative(
    alternative: &MethodAlternative,
    recorded: &RecordedProgress,
) -> Measurement {
    let components: Vec<Option<Measurement>> = alternative
        .components
        .iter()
        .map(|component| component.measure(recorded))
        .collect();

    let measured_percents: Vec<f64> = components
        .iter()
        .flatten()
        .map(|component| component.percent)
        .collect();

    Measurement {
        percent: average(&measured_percents),
        met: components
            .iter()
            .all(|component| component.is_some_and(|component| component.met)),
    }
}

fn average(values: &[f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }

    values.iter().sum::<f64>() / as_f64(values.len())
}

#[derive(Clone, Copy)]
struct Measurement {
    percent: f64,
    met: bool,
}

impl MethodComponent {
    fn measure(&self, recorded: &RecordedProgress) -> Option<Measurement> {
        let page = || recorded.highest_page_in(self.book);
        let lesson = || recorded.highest_lesson_in(self.book);

        match self.milestone {
            MethodMilestone::Page(target) => Some(Measurement::against(page(), target)),
            MethodMilestone::Lesson(target) => Some(Measurement::against(lesson(), target)),
            MethodMilestone::PageAndLesson {
                page: page_target,
                lesson: lesson_target,
            } => {
                let page: Measurement = Measurement::against(page(), page_target);
                let lesson: Measurement = Measurement::against(lesson(), lesson_target);

                Some(Measurement {
                    percent: page.percent.midpoint(lesson.percent),
                    met: page.met && lesson.met,
                })
            }
            MethodMilestone::Phase(target) => Some(Measurement::against(
                recorded.highest_phase_in(self.book),
                target,
            )),
            MethodMilestone::Module(_)
            | MethodMilestone::ExerciseRange { .. }
            | MethodMilestone::Complete
            | MethodMilestone::Unmeasured => None,
        }
    }
}

impl Measurement {
    fn against(recorded: f64, target: u32) -> Self {
        let target: f64 = f64::from(target);

        Self {
            percent: percentage(recorded, target),
            met: recorded >= target,
        }
    }
}

struct ExamProgress {
    level: Option<ProgressionLevel>,
    msa_percent: f64,
    method_percent: f64,
    combined_percent: f64,
}

impl ExamProgress {
    const fn journey_complete() -> Self {
        Self {
            level: None,
            msa_percent: 100.0,
            method_percent: 100.0,
            combined_percent: 100.0,
        }
    }
}

fn progress_towards_next_exam(
    checkpoints: &[Checkpoint],
    catalog: &InstrumentRequirements,
    recorded: &RecordedProgress,
) -> ExamProgress {
    checkpoints
        .iter()
        .filter(|checkpoint| !checkpoint.is_achieved())
        .find_map(|checkpoint| {
            catalog
                .requirement_for(checkpoint.level)
                .map(|requirement| exam_progress(requirement, recorded))
        })
        .unwrap_or_else(ExamProgress::journey_complete)
}

fn exam_progress(requirement: &TestRequirement, recorded: &RecordedProgress) -> ExamProgress {
    let msa_percent: f64 = measure_theory(requirement, recorded).percent;
    let method_percent: f64 = measure_method(requirement, recorded).percent;

    ExamProgress {
        level: Some(requirement.level),
        msa_percent,
        method_percent,
        combined_percent: msa_percent.midpoint(method_percent),
    }
}

fn overall_checkpoint_percent(checkpoints: &[Checkpoint], next_exam_percent: f64) -> f64 {
    if checkpoints.iter().all(Checkpoint::is_achieved) {
        return 100.0;
    }

    let achieved: usize = checkpoints
        .iter()
        .filter(|checkpoint| checkpoint.is_achieved())
        .count();

    (as_f64(achieved) + next_exam_percent / 100.0) / as_f64(checkpoints.len()) * 100.0
}

fn percentage(current: f64, max: f64) -> f64 {
    (current / max * 100.0).min(100.0)
}

fn as_f64(count: usize) -> f64 {
    f64::from(u32::try_from(count).unwrap_or(u32::MAX))
}

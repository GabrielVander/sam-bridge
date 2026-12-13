use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;

use lib_student::{
    AssessStudentProgressError, AssessStudentProgressUseCase, Lesson, ProgressOutcome,
    RetrieveStudentLessonsUseCase, StudentId, StudentLessons,
};

use crate::errors::adapters::error_report::ErrorReportDto;
use crate::errors::adapters::panic_report::{panic_report, reporting_panics};
use crate::lessons::adapters::lessons_state::{LessonItemDto, LessonKindDto, LessonsState};
use crate::lessons::adapters::progress::ProgressDto;
use crate::presentation::adapters::state_stream::StateStream;

pub struct LessonsPresenter {
    use_cases: LessonsUseCases,
    states: StateStream<LessonsState>,
    latest_load: Mutex<u64>,
}

impl LessonsPresenter {
    #[must_use]
    pub fn new(use_cases: LessonsUseCases) -> Self {
        Self {
            use_cases,
            states: StateStream::starting_with(LessonsState::Idle),
            latest_load: Mutex::default(),
        }
    }

    pub const fn states(&self) -> &StateStream<LessonsState> {
        &self.states
    }

    pub fn load(&self, student_id: String) {
        let this_load: u64 = self.start_loading();

        let id = StudentId::new(student_id);
        thread::scope(|scope| {
            let progress = scope.spawn(|| self.use_cases.assess_student_progress.execute(&id));

            match self.retrieve_lessons_of(&id) {
                Ok(lessons) => self.finish(
                    this_load,
                    LessonsState::Loaded {
                        msa: items_of(lessons.msa, LessonKindDto::Msa),
                        method: items_of(lessons.method, LessonKindDto::Method),
                        progress: progress_shown_for(progress.join()),
                    },
                ),
                Err(report) => {
                    self.finish(this_load, LessonsState::Failure { report });
                    // Left unjoined, a panic here would surface when the scope ends.
                    let _ = progress.join();
                }
            }
        });
    }

    fn start_loading(&self) -> u64 {
        let mut latest_load = self.latest_load();

        *latest_load = latest_load.wrapping_add(1);
        self.states.emit(LessonsState::Loading);
        *latest_load
    }

    fn retrieve_lessons_of(&self, id: &StudentId) -> Result<StudentLessons, ErrorReportDto> {
        reporting_panics(|| self.use_cases.retrieve_student_lessons.execute(id))?
            .map_err(ErrorReportDto::from)
    }

    // The lock is held while emitting, so another load cannot start in between.
    fn finish(&self, load: u64, state: LessonsState) {
        let latest_load = self.latest_load();

        if *latest_load == load {
            self.states.emit(state);
        }
    }

    fn latest_load(&self) -> MutexGuard<'_, u64> {
        self.latest_load
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

fn items_of(lessons: Vec<Lesson>, kind: LessonKindDto) -> Vec<LessonItemDto> {
    lessons
        .into_iter()
        .map(|lesson| LessonItemDto::of(lesson, kind))
        .collect()
}

fn progress_shown_for(
    assessment: thread::Result<Result<ProgressOutcome, AssessStudentProgressError>>,
) -> ProgressDto {
    match assessment {
        Ok(outcome) => outcome.into(),
        Err(panic) => ProgressDto::Unavailable {
            report: panic_report(panic.as_ref()),
        },
    }
}

pub struct LessonsUseCases {
    pub retrieve_student_lessons: RetrieveStudentLessonsUseCase,
    pub assess_student_progress: AssessStudentProgressUseCase,
}

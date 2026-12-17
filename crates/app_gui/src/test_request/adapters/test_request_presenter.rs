use std::sync::{Mutex, MutexGuard, PoisonError};

use lib_test_request::{DraftTestRequestUseCase, RenderTestRequestUseCase, StudentId, TestRequest};

use crate::errors::adapters::error_report::ErrorReportDto;
use crate::errors::adapters::panic_report::reporting_panics;
use crate::presentation::adapters::state_stream::StateStream;
use crate::test_request::adapters::test_request_state::{TestRequestDto, TestRequestState};

const FORM_NAME: &str = "Pedido de teste";

pub struct TestRequestPresenter {
    use_cases: TestRequestUseCases,
    states: StateStream<TestRequestState>,
    latest_work: Mutex<u64>,
}

impl TestRequestPresenter {
    #[must_use]
    pub fn new(use_cases: TestRequestUseCases) -> Self {
        Self {
            use_cases,
            states: StateStream::starting_with(TestRequestState::Idle),
            latest_work: Mutex::default(),
        }
    }

    pub const fn states(&self) -> &StateStream<TestRequestState> {
        &self.states
    }

    pub fn draft(&self, student_id: String) {
        let this_draft: u64 = self.start_drafting();

        let student = StudentId::new(student_id);
        self.finish(
            this_draft,
            reporting_panics(|| self.drafted(&student)).unwrap_or_else(failure),
        );
    }

    pub fn revise(&self, request: TestRequestDto) {
        let this_revision: u64 = advance(&mut self.latest_work());

        self.finish(
            this_revision,
            reporting_panics(|| self.revised(request)).unwrap_or_else(failure),
        );
    }

    fn start_drafting(&self) -> u64 {
        let mut latest_work = self.latest_work();

        self.states.emit(TestRequestState::Drafting);
        advance(&mut latest_work)
    }

    // The lock is held while emitting, so newer work cannot start in between.
    fn finish(&self, work: u64, state: TestRequestState) {
        let latest_work = self.latest_work();

        if *latest_work == work {
            self.states.emit(state);
        }
    }

    fn latest_work(&self) -> MutexGuard<'_, u64> {
        self.latest_work
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn drafted(&self, student: &StudentId) -> TestRequestState {
        match self.use_cases.draft_test_request.execute(student) {
            Ok(request) => self.typeset(request),
            Err(error) => failure(error.into()),
        }
    }

    fn revised(&self, request: TestRequestDto) -> TestRequestState {
        match TestRequest::try_from(request) {
            Ok(request) => self.typeset(request),
            Err(error) => failure(error.into()),
        }
    }

    fn typeset(&self, request: TestRequest) -> TestRequestState {
        match self.use_cases.render_test_request.execute(&request) {
            Ok(form) => TestRequestState::Editing {
                file_name: file_name_for(&request.student),
                request: Box::new(request.into()),
                pdf: form.pdf,
                preview: form.preview,
            },
            Err(error) => failure(error.into()),
        }
    }
}

// The name ends up in a file path, so a student's name may not add folders to it.
fn file_name_for(student: &str) -> String {
    if student.is_empty() {
        format!("{FORM_NAME}.pdf")
    } else {
        format!("{FORM_NAME} - {}.pdf", student.replace(['/', '\\'], "-"))
    }
}

const fn advance(latest_work: &mut u64) -> u64 {
    *latest_work = latest_work.wrapping_add(1);
    *latest_work
}

const fn failure(report: ErrorReportDto) -> TestRequestState {
    TestRequestState::Failure { report }
}

pub struct TestRequestUseCases {
    pub draft_test_request: DraftTestRequestUseCase,
    pub render_test_request: RenderTestRequestUseCase,
}

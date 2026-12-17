use lib_test_request::{DraftTestRequestUseCase, RenderTestRequestUseCase, StudentId, TestRequest};

use crate::errors::adapters::error_report::ErrorReportDto;
use crate::errors::adapters::panic_report::reporting_panics;
use crate::presentation::adapters::state_stream::StateStream;
use crate::test_request::adapters::test_request_state::{TestRequestDto, TestRequestState};

pub struct TestRequestPresenter {
    use_cases: TestRequestUseCases,
    states: StateStream<TestRequestState>,
}

impl TestRequestPresenter {
    #[must_use]
    pub fn new(use_cases: TestRequestUseCases) -> Self {
        Self {
            use_cases,
            states: StateStream::starting_with(TestRequestState::Idle),
        }
    }

    pub const fn states(&self) -> &StateStream<TestRequestState> {
        &self.states
    }

    pub fn draft(&self, student_id: String) {
        self.states.emit(TestRequestState::Drafting);

        let student = StudentId::new(student_id);
        self.states
            .emit(reporting_panics(|| self.drafted(&student)).unwrap_or_else(failure));
    }

    pub fn revise(&self, request: TestRequestDto) {
        self.states
            .emit(reporting_panics(|| self.revised(request)).unwrap_or_else(failure));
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
                request: request.into(),
                pdf: form.pdf,
                preview: form.preview,
            },
            Err(error) => failure(error.into()),
        }
    }
}

const fn failure(report: ErrorReportDto) -> TestRequestState {
    TestRequestState::Failure { report }
}

pub struct TestRequestUseCases {
    pub draft_test_request: DraftTestRequestUseCase,
    pub render_test_request: RenderTestRequestUseCase,
}

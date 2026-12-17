use std::sync::Arc;

use flutter_rust_bridge::frb;

use crate::frb_generated::StreamSink;
use crate::test_request::adapters::test_request_presenter::TestRequestPresenter;
use crate::test_request::adapters::test_request_state::{TestRequestDto, TestRequestState};

pub struct TestRequestBridge {
    presenter: Arc<TestRequestPresenter>,
}

impl TestRequestBridge {
    #[frb(ignore)]
    #[must_use]
    pub const fn over(presenter: Arc<TestRequestPresenter>) -> Self {
        Self { presenter }
    }

    #[frb(sync)]
    #[must_use]
    pub fn state(&self) -> TestRequestState {
        self.presenter.states().current()
    }

    pub fn states(&self, sink: StreamSink<TestRequestState>) {
        self.presenter
            .states()
            .subscribe(move |state| sink.add(state).is_ok());
    }

    pub fn draft(&self, student_id: String) {
        self.presenter.draft(student_id);
    }

    pub fn revise(&self, request: TestRequestDto) {
        self.presenter.revise(request);
    }
}

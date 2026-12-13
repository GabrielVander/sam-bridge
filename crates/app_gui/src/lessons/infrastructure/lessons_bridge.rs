use std::sync::Arc;

use flutter_rust_bridge::frb;

use crate::frb_generated::StreamSink;
use crate::lessons::adapters::lessons_presenter::LessonsPresenter;
use crate::lessons::adapters::lessons_state::LessonsState;

pub struct LessonsBridge {
    presenter: Arc<LessonsPresenter>,
}

impl LessonsBridge {
    #[frb(ignore)]
    #[must_use]
    pub const fn over(presenter: Arc<LessonsPresenter>) -> Self {
        Self { presenter }
    }

    #[frb(sync)]
    #[must_use]
    pub fn state(&self) -> LessonsState {
        self.presenter.states().current()
    }

    pub fn states(&self, sink: StreamSink<LessonsState>) {
        self.presenter
            .states()
            .subscribe(move |state| sink.add(state).is_ok());
    }

    pub fn load(&self, student_id: String) {
        self.presenter.load(student_id);
    }
}

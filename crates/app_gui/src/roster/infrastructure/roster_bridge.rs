use std::sync::Arc;

use flutter_rust_bridge::frb;

use crate::frb_generated::StreamSink;
use crate::roster::adapters::roster_presenter::RosterPresenter;
use crate::roster::adapters::roster_state::RosterState;

/// Filters are synchronous, so quick keystrokes always apply in the order they were typed.
pub struct RosterBridge {
    presenter: Arc<RosterPresenter>,
}

impl RosterBridge {
    #[frb(ignore)]
    #[must_use]
    pub const fn over(presenter: Arc<RosterPresenter>) -> Self {
        Self { presenter }
    }

    #[frb(sync)]
    #[must_use]
    pub fn state(&self) -> RosterState {
        self.presenter.states().current()
    }

    pub fn states(&self, sink: StreamSink<RosterState>) {
        self.presenter
            .states()
            .subscribe(move |state| sink.add(state).is_ok());
    }

    pub fn open(&self) {
        self.presenter.open();
    }

    pub fn load(&self) {
        self.presenter.load();
    }

    #[frb(sync)]
    #[must_use]
    pub fn searched_name(&self) -> String {
        self.presenter.searched_name()
    }

    #[frb(sync)]
    pub fn search(&self, name: &str) {
        self.presenter.search(name);
    }

    #[frb(sync)]
    pub fn clear_search(&self) {
        self.presenter.clear_search();
    }

    #[frb(sync)]
    pub fn choose_locations(&self, locations: Vec<String>) {
        self.presenter.choose_locations(locations);
    }

    #[frb(sync)]
    pub fn remove_location(&self, location: &str) {
        self.presenter.remove_location(location);
    }

    #[frb(sync)]
    pub fn clear_filters(&self) {
        self.presenter.clear_filters();
    }
}

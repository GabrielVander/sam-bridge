use std::sync::Arc;

use flutter_rust_bridge::frb;

use crate::authentication::adapters::auth_presenter::AuthPresenter;
use crate::authentication::infrastructure::auth_bridge::AuthBridge;
use crate::lessons::adapters::lessons_presenter::LessonsPresenter;
use crate::lessons::infrastructure::lessons_bridge::LessonsBridge;
use crate::roster::adapters::roster_presenter::RosterPresenter;
use crate::roster::infrastructure::roster_bridge::RosterBridge;

pub struct ApplicationFacade {
    authentication: Arc<AuthPresenter>,
    roster: Arc<RosterPresenter>,
    lessons: Arc<LessonsPresenter>,
}

impl ApplicationFacade {
    #[frb(ignore)]
    #[must_use]
    pub fn new(
        authentication: AuthPresenter,
        roster: RosterPresenter,
        lessons: LessonsPresenter,
    ) -> Self {
        Self {
            authentication: Arc::new(authentication),
            roster: Arc::new(roster),
            lessons: Arc::new(lessons),
        }
    }

    #[frb(sync)]
    #[must_use]
    pub fn authentication(&self) -> AuthBridge {
        AuthBridge::over(self.authentication.clone())
    }

    #[frb(sync)]
    #[must_use]
    pub fn roster(&self) -> RosterBridge {
        RosterBridge::over(self.roster.clone())
    }

    #[frb(sync)]
    #[must_use]
    pub fn lessons(&self) -> LessonsBridge {
        LessonsBridge::over(self.lessons.clone())
    }
}

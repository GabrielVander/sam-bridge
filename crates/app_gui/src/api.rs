pub mod roster;

use std::sync::Arc;

use flutter_rust_bridge::frb;
use lib_student::RetrieveAllAvailableStudentsUseCase;

use crate::api::roster::RetrieveAllAvailableStudentsOutcomeDto;
use crate::authentication::adapters::auth_presenter::{AuthPresenter, AuthUseCases};
use crate::authentication::infrastructure::auth_bridge::AuthBridge;
use crate::lessons::adapters::lessons_presenter::{LessonsPresenter, LessonsUseCases};
use crate::lessons::infrastructure::lessons_bridge::LessonsBridge;

pub struct ApplicationFacade {
    use_cases: UseCases,
    authentication: Arc<AuthPresenter>,
    lessons: Arc<LessonsPresenter>,
}

impl ApplicationFacade {
    #[frb(ignore)]
    #[must_use]
    pub fn new(
        authentication: AuthUseCases,
        lessons: LessonsUseCases,
        use_cases: UseCases,
    ) -> Self {
        Self {
            authentication: Arc::new(AuthPresenter::new(authentication)),
            lessons: Arc::new(LessonsPresenter::new(lessons)),
            use_cases,
        }
    }

    #[frb(sync)]
    #[must_use]
    pub fn authentication(&self) -> AuthBridge {
        AuthBridge::over(self.authentication.clone())
    }

    #[frb(sync)]
    #[must_use]
    pub fn lessons(&self) -> LessonsBridge {
        LessonsBridge::over(self.lessons.clone())
    }

    #[must_use]
    pub fn retrieve_all_available_students(&self) -> RetrieveAllAvailableStudentsOutcomeDto {
        self.use_cases
            .retrieve_all_available_students
            .execute()
            .into()
    }
}

#[frb(ignore)]
pub struct UseCases {
    pub retrieve_all_available_students: RetrieveAllAvailableStudentsUseCase,
}

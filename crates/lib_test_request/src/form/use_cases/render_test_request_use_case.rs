use std::sync::Arc;

use crate::form::{FormTypesetterGateway, RenderedForm, TestRequest, TypesettingError};

#[derive(Clone)]
pub struct RenderTestRequestUseCase {
    typesetter: Arc<dyn FormTypesetterGateway>,
}

impl RenderTestRequestUseCase {
    pub fn new(typesetter: Arc<dyn FormTypesetterGateway>) -> Self {
        Self { typesetter }
    }

    pub fn execute(&self, request: &TestRequest) -> Result<RenderedForm, TypesettingError> {
        self.typesetter.typeset(request)
    }
}

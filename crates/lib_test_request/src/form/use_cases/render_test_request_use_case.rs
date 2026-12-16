use std::sync::Arc;

use crate::form::{FormTypesetter, RenderedForm, TestRequest, TypesettingError};

#[derive(Clone)]
pub struct RenderTestRequestUseCase {
    typesetter: Arc<dyn FormTypesetter>,
}

impl RenderTestRequestUseCase {
    pub fn new(typesetter: Arc<dyn FormTypesetter>) -> Self {
        Self { typesetter }
    }

    pub fn execute(&self, request: &TestRequest) -> Result<RenderedForm, TypesettingError> {
        self.typesetter.typeset(request)
    }
}

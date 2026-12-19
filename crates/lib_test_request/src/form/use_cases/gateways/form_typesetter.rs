use thiserror::Error;

use crate::form::TestRequest;

pub trait FormTypesetterGateway: Send + Sync {
    fn typeset(&self, request: &TestRequest) -> Result<RenderedForm, TypesettingError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedForm {
    pub pdf: Vec<u8>,
    pub preview: Vec<u8>,
}

#[derive(Error, Debug, Clone, PartialEq, Eq)]
#[error("Unable to typeset the form: {details}")]
pub struct TypesettingError {
    pub details: String,
}

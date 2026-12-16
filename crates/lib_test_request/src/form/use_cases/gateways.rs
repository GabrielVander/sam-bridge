use chrono::NaiveDate;
use thiserror::Error;

use crate::form::{MusicianStage, StudentId, TestRequest};

pub trait StudentRecordGateway: Send + Sync {
    fn record_of(&self, student: &StudentId) -> Result<StudentRecord, StudentRecordGatewayError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StudentRecord {
    pub name: String,
    pub congregation: String,
    pub stage: MusicianStage,
    pub instrument: Option<String>,
    pub method: Option<String>,
}

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum StudentRecordGatewayError {
    #[error("Unable to retrieve the student record: {details}")]
    Transient { details: String },
    #[error("Unable to retrieve the student record: {details}")]
    UnexpectedResponse { details: String },
    #[error("Unable to retrieve the student record: {details}")]
    SessionExpired { details: String },
}

pub trait Calendar: Send + Sync {
    fn today(&self) -> NaiveDate;
}

pub trait FormTypesetter: Send + Sync {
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

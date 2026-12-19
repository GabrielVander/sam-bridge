use std::sync::Arc;

use crate::form::{
    CalendarGateway, StudentId, StudentRecordGateway, StudentRecordGatewayError, TestRequest,
};

#[derive(Clone)]
pub struct DraftTestRequestUseCase {
    students: Arc<dyn StudentRecordGateway>,
    calendar: Arc<dyn CalendarGateway>,
}

impl DraftTestRequestUseCase {
    pub fn new(
        students: Arc<dyn StudentRecordGateway>,
        calendar: Arc<dyn CalendarGateway>,
    ) -> Self {
        Self { students, calendar }
    }

    pub fn execute(&self, student: &StudentId) -> Result<TestRequest, StudentRecordGatewayError> {
        let record = self.students.record_of(student)?;

        Ok(TestRequest {
            date: self.calendar.today(),
            locality: String::new(),
            kind: record.stage.next_request_kind(record.instrument.as_deref()),
            student: record.name,
            congregation: record.congregation,
            instrument: record.instrument.unwrap_or_default(),
            method: record.method.unwrap_or_default(),
        })
    }
}

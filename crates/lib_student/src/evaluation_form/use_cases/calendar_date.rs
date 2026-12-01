use chrono::NaiveDate;

use crate::evaluation_form::EvaluationFormError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalendarDate {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl TryFrom<CalendarDate> for NaiveDate {
    type Error = EvaluationFormError;

    fn try_from(date: CalendarDate) -> Result<Self, Self::Error> {
        Self::from_ymd_opt(date.year, date.month, date.day)
            .ok_or(EvaluationFormError::InvalidTestDate)
    }
}

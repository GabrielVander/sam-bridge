use crate::form::CalendarGateway;
use chrono::{Local, NaiveDate};

pub struct SystemCalendar;

impl CalendarGateway for SystemCalendar {
    fn today(&self) -> NaiveDate {
        Local::now().date_naive()
    }
}

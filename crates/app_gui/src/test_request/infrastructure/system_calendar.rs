use chrono::{Local, NaiveDate};
use lib_test_request::CalendarGateway;

pub struct SystemCalendar;

impl CalendarGateway for SystemCalendar {
    fn today(&self) -> NaiveDate {
        Local::now().date_naive()
    }
}

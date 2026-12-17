use chrono::{Local, NaiveDate};
use lib_test_request::Calendar;

pub struct SystemCalendar;

impl Calendar for SystemCalendar {
    fn today(&self) -> NaiveDate {
        Local::now().date_naive()
    }
}

use chrono::NaiveDate;

pub trait CalendarGateway: Send + Sync {
    fn today(&self) -> NaiveDate;
}

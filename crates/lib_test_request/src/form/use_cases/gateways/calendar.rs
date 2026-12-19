use chrono::NaiveDate;

pub trait Calendar: Send + Sync {
    fn today(&self) -> NaiveDate;
}

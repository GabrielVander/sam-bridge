use chrono::NaiveDate;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestRequest {
    pub date: NaiveDate,
    pub locality: String,
    pub student: String,
    pub congregation: String,
    pub instrument: String,
    pub method: String,
    pub kind: Option<RequestKind>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequestKind {
    YouthMeeting,
    OfficialService,
    InstrumentChange { from: String, to: String },
}

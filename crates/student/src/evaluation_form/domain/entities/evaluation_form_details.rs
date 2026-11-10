use chrono::NaiveDate;

use crate::evaluation_form::domain::entities::Evaluation;
use crate::musician::domain::entities::Instrument;

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct EvaluationFormDetails {
    pub candidate_name: String,
    pub instrument: Option<Instrument>,
    pub congregation: String,
    pub municipality: String,
    pub test_date: NaiveDate,
    pub evaluation: Evaluation,
}

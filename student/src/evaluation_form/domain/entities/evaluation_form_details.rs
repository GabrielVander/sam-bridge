use crate::shared::domain::entities::Instrument;

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct EvaluationFormDetails {
    pub candidate_name: String,
    pub instrument: Option<Instrument>,
    pub congregation: String,
    pub municipality: String,
}

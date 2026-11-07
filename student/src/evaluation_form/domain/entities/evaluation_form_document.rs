#[derive(Debug, PartialEq, Eq, Clone)]
pub struct EvaluationFormDocument {
    pub file_name: String,
    pub pdf_bytes: Vec<u8>,
}

use crate::evaluation_form::TestType;

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct EvaluationDefaults {
    pub test_type: Option<TestType>,
    pub method_name: Option<String>,
}

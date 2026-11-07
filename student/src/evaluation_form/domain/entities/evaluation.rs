#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Evaluation {
    Test {
        test_type: TestType,
        practical_only: bool,
        method_name: String,
    },
    MsaConclusion,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum TestType {
    YouthService,
    OfficialService,
    Officialization,
    Exchange,
    Return,
}

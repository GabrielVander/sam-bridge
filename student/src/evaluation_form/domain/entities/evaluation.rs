#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Evaluation {
    Test {
        test_type: TestType,
        practical_only: bool,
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

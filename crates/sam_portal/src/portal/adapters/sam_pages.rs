#[derive(Debug, PartialEq, Eq, Clone)]
pub struct SamStudent {
    pub id: String,
    pub name: String,
    pub location: String,
    pub role: String,
    pub instrument: String,
    pub level: String,
}

#[derive(Debug, PartialEq, Eq, Clone, Default)]
pub struct StudentLessonsPage {
    pub msa: Vec<MsaLesson>,
    pub method: Vec<MethodLesson>,
}

#[derive(Debug, PartialEq, Eq, Clone, Default)]
pub struct MsaLesson {
    pub id: Option<String>,
    pub date: Option<String>,
    pub phases: Option<String>,
    pub pages: Option<String>,
    pub lessons: Option<String>,
    pub clefs: Option<String>,
    pub description: Option<String>,
    pub authorizer: Option<String>,
}

#[derive(Debug, PartialEq, Eq, Clone, Default)]
pub struct MethodLesson {
    pub id: Option<String>,
    pub pages: Option<String>,
    pub lesson: Option<String>,
    pub method: Option<String>,
    pub date: Option<String>,
    pub authorizer: Option<String>,
    pub registration_date: Option<String>,
    pub observations: Option<String>,
}

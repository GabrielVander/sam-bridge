use crate::musician::StudentId;
use crate::roster::{Location, StudentPosition};

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Student {
    pub id: StudentId,
    pub name: String,
    pub position: StudentPosition,
    pub location: Location,
}

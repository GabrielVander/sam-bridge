use crate::roster::domain::entities::location::Location;
use crate::roster::domain::entities::student_position::StudentPosition;
use crate::shared::domain::entities::StudentId;

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Student {
    pub id: StudentId,
    pub name: String,
    pub position: StudentPosition,
    pub location: Location,
}

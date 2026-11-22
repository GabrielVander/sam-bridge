#![allow(dead_code)]

use student::lessons::MusicianProfileGateway;

use student::lessons::MusicianProfileGatewayError;

use student::lessons::StudentLessonsGateway;

use student::lessons::StudentLessonsGatewayError;

use student::lessons::Checkpoint;

use student::lessons::Lesson;

use student::lessons::MethodBook;

use student::lessons::MusicianProfile;

use student::lessons::ProgressAssessment;

use student::lessons::ProgressionLevel;

use student::lessons::Range;

use student::lessons::StudentLessons;
use student::musician::StudentId;
use student::roster::{Student, StudentGateway, StudentGatewayError};

pub struct FakeStudentGateway {
    result: Result<Vec<Student>, StudentGatewayError>,
}

impl FakeStudentGateway {
    pub const fn returning(result: Result<Vec<Student>, StudentGatewayError>) -> Self {
        Self { result }
    }
}

impl StudentGateway for FakeStudentGateway {
    fn get_available_records(&self) -> Result<Vec<Student>, StudentGatewayError> {
        self.result.clone()
    }
}

pub struct FakeStudentLessonsGateway {
    result: Result<StudentLessons, StudentLessonsGatewayError>,
}

impl FakeStudentLessonsGateway {
    pub const fn returning(result: Result<StudentLessons, StudentLessonsGatewayError>) -> Self {
        Self { result }
    }
}

impl StudentLessonsGateway for FakeStudentLessonsGateway {
    fn get_all_for_student_with_id(
        &self,
        _id: &StudentId,
    ) -> Result<StudentLessons, StudentLessonsGatewayError> {
        self.result.clone()
    }
}

pub struct FakeMusicianProfileGateway {
    result: Result<MusicianProfile, MusicianProfileGatewayError>,
}

impl FakeMusicianProfileGateway {
    pub const fn returning(result: Result<MusicianProfile, MusicianProfileGatewayError>) -> Self {
        Self { result }
    }
}

impl MusicianProfileGateway for FakeMusicianProfileGateway {
    fn get_by_id(&self, _id: &StudentId) -> Result<MusicianProfile, MusicianProfileGatewayError> {
        self.result.clone()
    }
}

pub fn msa_lesson(from: &str, to: &str) -> Lesson {
    Lesson {
        phase: Some(Range::new(from.to_owned(), to.to_owned())),
        ..Lesson::default()
    }
}

pub fn method_lesson_in(book: MethodBook, page: &str, lesson: &str) -> Lesson {
    Lesson {
        method_books: vec![book],
        ..method_lesson(page, lesson)
    }
}

pub fn method_lesson(page: &str, lesson: &str) -> Lesson {
    Lesson {
        page: Some(Range::single(page.to_owned())),
        lesson: Some(Range::single(lesson.to_owned())),
        ..Lesson::default()
    }
}

pub fn method_phase_lesson(phase: &str) -> Lesson {
    Lesson {
        phase: Some(Range::single(phase.to_owned())),
        ..Lesson::default()
    }
}

pub fn checkpoint(assessment: &ProgressAssessment, level: ProgressionLevel) -> Option<&Checkpoint> {
    assessment
        .checkpoints
        .iter()
        .find(|checkpoint| checkpoint.level == level)
}

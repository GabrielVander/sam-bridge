#![allow(dead_code)]

use std::sync::Arc;

use lib_student::{
    AssessStudentProgressError, AssessStudentProgressUseCase, Checkpoint, Instrument, Lesson,
    MethodBook, MusicianLevel, MusicianProfile, MusicianProfileGateway,
    MusicianProfileGatewayError, ProgressAssessment, ProgressOutcome, ProgressionLevel, Range,
    Student, StudentGateway, StudentGatewayError, StudentId, StudentLessons, StudentLessonsGateway,
    StudentLessonsGatewayError, StudentProfile,
};

pub fn assessment_of(
    level: MusicianLevel,
    instrument: Instrument,
    msa: &[Lesson],
    method: &[Lesson],
) -> Option<ProgressAssessment> {
    match assessed(level, instrument, msa, method) {
        Ok(ProgressOutcome::Assessed(assessment)) => Some(assessment),
        _ => None,
    }
}

pub fn assessed(
    level: MusicianLevel,
    instrument: Instrument,
    msa: &[Lesson],
    method: &[Lesson],
) -> Result<ProgressOutcome, AssessStudentProgressError> {
    let profile = MusicianProfile {
        level,
        instrument: Some(instrument),
    };
    let lessons = StudentLessons {
        msa: msa.to_vec(),
        method: method.to_vec(),
    };

    AssessStudentProgressUseCase::new(
        Arc::new(FakeMusicianProfileGateway::returning(Ok(
            StudentProfile::Musician(profile),
        ))),
        Arc::new(FakeStudentLessonsGateway::returning(Ok(lessons))),
    )
    .execute(&StudentId::new("500132".to_owned()))
}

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
    result: Result<StudentProfile, MusicianProfileGatewayError>,
}

impl FakeMusicianProfileGateway {
    pub const fn returning(result: Result<StudentProfile, MusicianProfileGatewayError>) -> Self {
        Self { result }
    }
}

impl MusicianProfileGateway for FakeMusicianProfileGateway {
    fn get_by_id(&self, _id: &StudentId) -> Result<StudentProfile, MusicianProfileGatewayError> {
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

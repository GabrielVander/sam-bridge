use chrono::Datelike;
use lib_student::{Clef, Lesson, Range};

use crate::errors::adapters::error_report::ErrorReportDto;
use crate::lessons::adapters::progress::ProgressDto;

#[derive(Debug, Clone, PartialEq)]
pub enum LessonsState {
    Idle,
    Loading,
    Loaded {
        msa: Vec<LessonItemDto>,
        method: Vec<LessonItemDto>,
        progress: ProgressDto,
    },
    Failure {
        report: ErrorReportDto,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LessonItemDto {
    pub kind: LessonKindDto,
    pub date: Option<DateDto>,
    pub phase: String,
    pub page: String,
    pub lesson: String,
    pub clef: Option<ClefDto>,
    pub description: String,
    pub instructor: String,
    pub method: String,
    pub has_notes: bool,
}

impl LessonItemDto {
    pub(crate) fn of(lesson: Lesson, kind: LessonKindDto) -> Self {
        let description: String = lesson.description.unwrap_or_default();
        let instructor: String = lesson.instructor.unwrap_or_default();

        Self {
            kind,
            has_notes: lesson.clef.is_some() || !description.is_empty() || !instructor.is_empty(),
            date: lesson.date.map(DateDto::from),
            phase: describe(lesson.phase),
            page: describe(lesson.page),
            lesson: describe(lesson.lesson),
            clef: lesson.clef.map(ClefDto::from),
            description,
            instructor,
            method: lesson.method.unwrap_or_default(),
        }
    }
}

fn describe(range: Option<Range>) -> String {
    match range {
        None => String::new(),
        Some(Range { from, to }) if from == to => from,
        Some(Range { from, to }) => format!("{from} - {to}"),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LessonKindDto {
    Msa,
    Method,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateDto {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClefDto {
    G,
    C,
    F,
}

impl From<chrono::NaiveDate> for DateDto {
    fn from(date: chrono::NaiveDate) -> Self {
        Self {
            year: date.year(),
            month: date.month(),
            day: date.day(),
        }
    }
}

impl From<Clef> for ClefDto {
    fn from(clef: Clef) -> Self {
        match clef {
            Clef::G => Self::G,
            Clef::C => Self::C,
            Clef::F => Self::F,
        }
    }
}

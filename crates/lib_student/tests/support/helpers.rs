#![allow(dead_code)]

use std::sync::Arc;

use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::Pdf;
use hayro::hayro_syntax::page::Page;
use hayro::vello_cpu::Pixmap;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{PixmapSettings, RenderCache, RenderSettings, render};

use lib_student::lessons::AssessStudentProgressError;
use lib_student::lessons::AssessStudentProgressUseCase;
use lib_student::lessons::Checkpoint;
use lib_student::lessons::Lesson;
use lib_student::lessons::MethodBook;
use lib_student::lessons::MusicianProfile;
use lib_student::lessons::MusicianProfileGateway;
use lib_student::lessons::MusicianProfileGatewayError;
use lib_student::lessons::ProgressAssessment;
use lib_student::lessons::ProgressionLevel;
use lib_student::lessons::Range;
use lib_student::lessons::StudentLessons;
use lib_student::lessons::StudentLessonsGateway;
use lib_student::lessons::StudentLessonsGatewayError;
use lib_student::musician::{Instrument, MusicianLevel, StudentId};
use lib_student::roster::{Student, StudentGateway, StudentGatewayError};

const DOTS_PER_POINT: f32 = 4.0;
const COMPARISON_DOTS_PER_POINT: f32 = 2.0;
const DARK: u8 = 128;
// Anything darker than near-white, so the grey behind labels counts as ink too.
const INK: u8 = 240;
// Ink within this many comparison pixels (half a point) of the other's ink is drawn alike.
const REACH: i32 = 1;
const INK_TOLERANCE_IN_POINTS: f32 = 0.75;

pub fn assessed(
    level: MusicianLevel,
    instrument: Instrument,
    msa: &[Lesson],
    method: &[Lesson],
) -> Result<ProgressAssessment, AssessStudentProgressError> {
    let profile = MusicianProfile {
        level,
        instrument: Some(instrument),
    };
    let lessons = StudentLessons {
        msa: msa.to_vec(),
        method: method.to_vec(),
    };

    AssessStudentProgressUseCase::new(
        Arc::new(FakeMusicianProfileGateway::returning(Ok(profile))),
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

pub fn ink_on_first_page(pdf_bytes: Vec<u8>) -> Option<InkBounds> {
    let pdf = Pdf::new(pdf_bytes).ok()?;
    let pixmap = rasterised(pdf.pages().first()?, DOTS_PER_POINT);

    InkBounds::of(&pixmap)
}

/// The lightness, from black (0) to white (255), of the first page at a point given from its top left.
pub fn lightness_on_first_page(pdf_bytes: Vec<u8>, x: f32, y: f32) -> Option<u8> {
    let pdf = Pdf::new(pdf_bytes).ok()?;
    let pixmap = rasterised(pdf.pages().first()?, DOTS_PER_POINT);
    let to_pixel = |points: f32| {
        format!("{:.0}", points * DOTS_PER_POINT)
            .parse::<u16>()
            .ok()
    };

    Some(pixmap.sample(to_pixel(x)?, to_pixel(y)?).g)
}

/// A box on a page, in points from its top left corner.
#[derive(Debug, Clone, Copy)]
pub struct Region {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

/// The share of ink in a region of a page with no ink of the other document within reach.
pub fn share_of_ink_drawn_differently(
    ours: Vec<u8>,
    theirs: Vec<u8>,
    page: usize,
    region: Region,
) -> Option<f64> {
    let ours = InkMap::of(
        &rasterised(
            Pdf::new(ours).ok()?.pages().get(page)?,
            COMPARISON_DOTS_PER_POINT,
        ),
        region,
    )?;
    let theirs = InkMap::of(
        &rasterised(
            Pdf::new(theirs).ok()?.pages().get(page)?,
            COMPARISON_DOTS_PER_POINT,
        ),
        region,
    )?;
    let unmatched: usize = ours
        .ink_away_from(&theirs)
        .checked_add(theirs.ink_away_from(&ours))?;
    let ink: usize = ours.inked.len().checked_add(theirs.inked.len())?;

    Some(f64::from(u32::try_from(unmatched).ok()?) / f64::from(u32::try_from(ink.max(1)).ok()?))
}

/// The pixels of a region holding any ink, grey included.
struct InkMap {
    inked: std::collections::HashSet<(i32, i32)>,
}

impl InkMap {
    fn of(pixmap: &Pixmap, region: Region) -> Option<Self> {
        let to_pixel = |points: f32| {
            format!("{:.0}", points * COMPARISON_DOTS_PER_POINT)
                .parse::<u16>()
                .ok()
        };
        let columns = to_pixel(region.left)?..to_pixel(region.right)?;
        let rows = to_pixel(region.top)?..to_pixel(region.bottom)?;

        Some(Self {
            inked: rows
                .flat_map(|y| columns.clone().map(move |x| (x, y)))
                .filter(|&(x, y)| pixmap.sample(x, y).g < INK)
                .map(|(x, y)| (i32::from(x), i32::from(y)))
                .collect(),
        })
    }

    fn ink_away_from(&self, other: &Self) -> usize {
        self.inked
            .iter()
            .filter(|&&(x, y)| !other.has_ink_near(x, y))
            .count()
    }

    fn has_ink_near(&self, x: i32, y: i32) -> bool {
        (-REACH..=REACH).any(|dy| {
            (-REACH..=REACH).any(|dx| {
                x.checked_add(dx)
                    .zip(y.checked_add(dy))
                    .is_some_and(|near| self.inked.contains(&near))
            })
        })
    }
}

fn rasterised(page: &Page, dots_per_point: f32) -> Pixmap {
    render(
        page,
        &RenderCache::new(),
        &InterpreterSettings::default(),
        &RenderSettings::default(),
        &PixmapSettings {
            x_scale: dots_per_point,
            y_scale: dots_per_point,
            bg_color: WHITE,
        },
    )
}

/// The smallest box, in points from the page's top left, holding every dark pixel.
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct InkBounds {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl InkBounds {
    fn of(pixmap: &Pixmap) -> Option<Self> {
        (0..pixmap.height())
            .flat_map(|y| (0..pixmap.width()).map(move |x| (x, y)))
            .filter(|&(x, y)| pixmap.sample(x, y).g < DARK)
            .map(|(x, y)| Self::of_pixel(f32::from(x), f32::from(y)))
            .reduce(Self::merged)
    }

    const fn of_pixel(x: f32, y: f32) -> Self {
        Self {
            left: x / DOTS_PER_POINT,
            top: y / DOTS_PER_POINT,
            right: (x + 1.0) / DOTS_PER_POINT,
            bottom: (y + 1.0) / DOTS_PER_POINT,
        }
    }

    const fn merged(self, other: Self) -> Self {
        Self {
            left: self.left.min(other.left),
            top: self.top.min(other.top),
            right: self.right.max(other.right),
            bottom: self.bottom.max(other.bottom),
        }
    }

    pub fn height(&self) -> f32 {
        self.bottom - self.top
    }
}

pub fn near(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() <= INK_TOLERANCE_IN_POINTS
}

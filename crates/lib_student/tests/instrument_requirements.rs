#![allow(clippy::unwrap_used, clippy::panic)]

use std::sync::Arc;

use MethodBook::*;
use ProgressionLevel::{OfficialService, Officialized, YouthService};
use lib_student::{
    AssessError, AssessStudentProgressError, AssessStudentProgressUseCase, Instrument, Lesson,
    MethodBook, MusicianLevel, MusicianProfile, MusicianProfileGateway,
    MusicianProfileGatewayError, ProgressAssessment, ProgressOutcome, ProgressionLevel, Range,
    RequirementStatus, StudentId, StudentLessons, StudentLessonsGateway,
    StudentLessonsGatewayError, StudentProfile,
};
use pretty_assertions::assert_eq;

const BEYOND_ANY_BOOK: u32 = 999;

#[test]
fn the_youth_meeting_needs_msa_phase_12_and_the_official_levels_phase_16() {
    for (level, phase) in [
        (YouthService, 12),
        (OfficialService, 16),
        (Officialized, 16),
    ] {
        assert!(msa_met(level, phase), "{level:?} at phase {phase}");
        assert!(!msa_met(level, phase - 1), "{level:?} one phase short");
    }
}

#[test]
fn the_candidate_level_has_no_requirement_to_meet() {
    let assessment = assess(
        MusicianLevel::Candidate,
        &Instrument::Violin,
        StudentLessons::default(),
    );

    assert_eq!(
        requirement_for(ProgressionLevel::Candidate, &assessment),
        RequirementStatus {
            msa_met: true,
            method_met: true
        }
    );
}

#[test]
fn violin_sheet() {
    assert_sheet(
        &Instrument::Violin,
        &[
            (YouthService, &[page(Laoureux1, 35)]),
            (
                YouthService,
                &[page_and_lesson(Ccb, 46, 113), lesson(HansSitt1, 6)],
            ),
            (YouthService, &[page(BrittenViolin1, 40)]),
            (
                OfficialService,
                &[unverifiable(Laoureux1), page(Laoureux3, 15)],
            ),
            (
                OfficialService,
                &[page_and_lesson(Ccb, 67, 162), lesson(HansSitt1, 14)],
            ),
            (OfficialService, &[page(BrittenViolin1, 55)]),
            (
                Officialized,
                &[unverifiable(Laoureux1), unverifiable(Laoureux3)],
            ),
            (Officialized, &[unverifiable(Ccb), unverifiable(HansSitt1)]),
            (Officialized, &[unverifiable(BrittenViolin1)]),
        ],
    );
}

#[test]
fn viola_sheet() {
    assert_sheet(
        &Instrument::Viola,
        &[
            (
                YouthService,
                &[lesson(BeginningStringsViola, 6), page(BertaVolmer1, 31)],
            ),
            (YouthService, &[page(BrittenViola1, 40)]),
            (
                OfficialService,
                &[page(BertaVolmer1, 62), page(ATuneADay3, 16)],
            ),
            (OfficialService, &[page(BrittenViola1, 55)]),
            (
                Officialized,
                &[unverifiable(BertaVolmer1), unverifiable(ATuneADay3)],
            ),
            (Officialized, &[unverifiable(BrittenViola1)]),
        ],
    );
}

#[test]
fn cello_sheet() {
    assert_sheet(
        &Instrument::Cello,
        &[
            (
                YouthService,
                &[
                    lesson(BeginningStringsCello, 6),
                    page_and_lesson(Dotzauer1, 34, 80),
                ],
            ),
            (YouthService, &[page(BrittenCello1, 40)]),
            (
                OfficialService,
                &[unverifiable(Dotzauer1), page_and_lesson(Dotzauer2, 3, 111)],
            ),
            (OfficialService, &[page(BrittenCello1, 52)]),
            (
                Officialized,
                &[unverifiable(Dotzauer1), page_and_lesson(Dotzauer2, 19, 154)],
            ),
            (Officialized, &[unverifiable(BrittenCello1)]),
        ],
    );
}

#[test]
fn flute_sheet() {
    assert_sheet(
        &Instrument::Flute,
        &[
            (YouthService, &[lesson(Pares, 41)]),
            (YouthService, &[page(Galli, 41)]),
            (YouthService, &[phase(AlmeidaDiasFlute, 13)]),
            (OfficialService, &[lesson(Pares, 62)]),
            (OfficialService, &[unverifiable(Galli)]),
            (OfficialService, &[phase(AlmeidaDiasFlute, 25)]),
            (Officialized, &[unverifiable(Pares)]),
            (Officialized, &[unverifiable(Galli)]),
            (Officialized, &[unverifiable(AlmeidaDiasFlute)]),
        ],
    );
}

#[test]
fn oboe_sheet() {
    assert_sheet(
        &Instrument::Oboe,
        &[
            (YouthService, &[unverifiable(RubankOboe1)]),
            (YouthService, &[page(GiampieriOboe, 21)]),
            (OfficialService, &[page(RubankOboe2, 16)]),
            (OfficialService, &[page(GiampieriOboe, 30)]),
            (Officialized, &[page(RubankOboe2, 30)]),
            (Officialized, &[page(GiampieriOboe, 50)]),
        ],
    );
}

#[test]
fn bassoon_sheet() {
    assert_sheet(
        &Instrument::Bassoon,
        &[
            (YouthService, &[page(GiampieriBassoon, 18)]),
            (YouthService, &[unverifiable(Weissenborn)]),
            (OfficialService, &[page(GiampieriBassoon, 26)]),
            (OfficialService, &[unverifiable(Weissenborn)]),
            (Officialized, &[page(GiampieriBassoon, 43)]),
            (Officialized, &[unverifiable(Weissenborn)]),
        ],
    );
}

#[test]
fn clarinet_sheet() {
    assert_sheet(
        &Instrument::Clarinet,
        &[
            (YouthService, &[page(GiampieriClarinet, 28)]),
            (YouthService, &[page(DomingosPecci, 29)]),
            (YouthService, &[unverifiable(GalperClarinet1)]),
            (OfficialService, &[page(GiampieriClarinet, 41)]),
            (OfficialService, &[page(DomingosPecci, 36)]),
            (OfficialService, &[lesson(NaborPiresCamargo, 36)]),
            (
                OfficialService,
                &[unverifiable(GalperClarinet1), page(GalperClarinet2, 18)],
            ),
            (Officialized, &[page(GiampieriClarinet, 63)]),
            (Officialized, &[unverifiable(DomingosPecci)]),
            (Officialized, &[unverifiable(NaborPiresCamargo)]),
            (
                Officialized,
                &[unverifiable(GalperClarinet1), page(GalperClarinet2, 29)],
            ),
        ],
    );
}

#[test]
fn bass_clarinet_sheet() {
    assert_sheet(
        &Instrument::BassClarinet,
        &[
            (YouthService, &[page(GiampieriClarinet, 28)]),
            (YouthService, &[unverifiable(GalperAltoBass1)]),
            (OfficialService, &[page(GiampieriClarinet, 36)]),
            (
                OfficialService,
                &[unverifiable(GalperAltoBass1), page(GalperAltoBass2, 18)],
            ),
            (Officialized, &[unverifiable(GiampieriClarinet)]),
            (
                Officialized,
                &[unverifiable(GalperAltoBass1), page(GalperAltoBass2, 29)],
            ),
        ],
    );
}

#[test]
fn every_saxophone_shares_one_sheet() {
    for saxophone in [
        Instrument::AltoSaxophone,
        Instrument::CurvedSopranoSaxophone,
        Instrument::StraightSopranoSaxophone,
        Instrument::TenorSaxophone,
    ] {
        assert_sheet(
            &saxophone,
            &[
                (YouthService, &[page(GiampieriSaxophone, 21)]),
                (YouthService, &[page(AmadeuRussoSaxophone, 25)]),
                (YouthService, &[phase(AlmeidaDiasSaxophone, 13)]),
                (OfficialService, &[page(GiampieriSaxophone, 30)]),
                (OfficialService, &[page(AmadeuRussoSaxophone, 40)]),
                (OfficialService, &[phase(AlmeidaDiasSaxophone, 25)]),
                (Officialized, &[page(GiampieriSaxophone, 50)]),
                (Officialized, &[page(AmadeuRussoSaxophone, 55)]),
                (Officialized, &[unverifiable(AlmeidaDiasSaxophone)]),
            ],
        );
    }
}

#[test]
fn trumpet_cornet_and_flugelhorn_share_one_sheet() {
    for instrument in [
        Instrument::Trumpet,
        Instrument::Cornet,
        Instrument::Flugelhorn,
    ] {
        assert_sheet(
            &instrument,
            &[
                (YouthService, &[unverifiable(RubankTrumpet)]),
                (OfficialService, &[unverifiable(Getchel2)]),
                (OfficialService, &[page(AmadeuRussoBrass, 30)]),
                (OfficialService, &[phase(AlmeidaDiasTrumpet, 25)]),
                (Officialized, &[unverifiable(Getchel2)]),
                (Officialized, &[page(AmadeuRussoBrass, 41)]),
                (Officialized, &[unverifiable(AlmeidaDiasTrumpet)]),
            ],
        );
    }
}

#[test]
fn french_horn_sheet() {
    assert_sheet(
        &Instrument::FrenchHorn,
        &[
            (
                YouthService,
                &[
                    unverifiable(RubankElementaryHorn),
                    lesson(AlmeidaDiasHorn, 73),
                ],
            ),
            (
                OfficialService,
                &[
                    unverifiable(RubankElementaryHorn),
                    unverifiable(RubankIntermediateHorn),
                    lesson(AlmeidaDiasHorn, 105),
                ],
            ),
            (
                Officialized,
                &[
                    unverifiable(RubankElementaryHorn),
                    unverifiable(RubankIntermediateHorn),
                    unverifiable(AlmeidaDiasHorn),
                ],
            ),
        ],
    );
}

#[test]
fn trombone_and_euphonium_share_one_sheet() {
    for instrument in [Instrument::Trombone, Instrument::Euphonium] {
        assert_sheet(
            &instrument,
            &[
                (YouthService, &[page(RubankTrombone, 24)]),
                (YouthService, &[phase(AlmeidaDiasTrombone, 13)]),
                (OfficialService, &[page(RubankTrombone, 37)]),
                (OfficialService, &[phase(AlmeidaDiasTrombone, 25)]),
                (Officialized, &[page(RubankTrombone, 48)]),
                (Officialized, &[unverifiable(AlmeidaDiasTrombone)]),
            ],
        );
    }
}

#[test]
fn tuba_sheet() {
    assert_sheet(
        &Instrument::Tuba,
        &[
            (YouthService, &[page(RubankTuba, 24)]),
            (YouthService, &[phase(AlmeidaDiasTuba, 13)]),
            (OfficialService, &[page(RubankTuba, 37)]),
            (OfficialService, &[phase(AlmeidaDiasTuba, 25)]),
            (Officialized, &[page(RubankTuba, 48)]),
            (Officialized, &[unverifiable(AlmeidaDiasTuba)]),
        ],
    );
}

#[test]
fn instruments_without_a_published_sheet_cannot_be_assessed() {
    for instrument in [
        Instrument::AltoClarinet,
        Instrument::EnglishHorn,
        Instrument::ContraltoViolin,
        Instrument::Unknown("BANDOLIM".to_owned()),
    ] {
        assert_eq!(
            outcome_for(
                MusicianLevel::Candidate,
                &instrument,
                StudentLessons::default()
            ),
            Err(AssessStudentProgressError::Assessment(
                AssessError::UnpublishedRequirements(instrument.clone())
            ))
        );
    }
}

fn msa_met(level: ProgressionLevel, phase: u32) -> bool {
    let lessons = StudentLessons {
        msa: vec![Lesson {
            phase: at(phase),
            ..Lesson::default()
        }],
        ..StudentLessons::default()
    };
    let assessment = assess(MusicianLevel::Candidate, &Instrument::Violin, lessons);

    requirement_for(level, &assessment).msa_met
}

/// Each row is one way to meet a level's method requirement: every milestone in it must be
/// reached. A row with an unverifiable milestone is never met, but its other milestones
/// still count as progress.
fn assert_sheet(instrument: &Instrument, rows: &[(ProgressionLevel, &[Milestone])]) {
    for (level, milestones) in rows {
        if milestones.iter().all(Milestone::is_verifiable) {
            assert_needs_every_milestone(milestones, |reached| {
                method_met(instrument, *level, reached)
            });
        } else {
            assert_never_met(instrument, *level, milestones);
            assert_needs_every_milestone(milestones, |reached| {
                method_progress(instrument, *level, reached) >= 100.0
            });
        }
    }
}

fn assert_never_met(instrument: &Instrument, level: ProgressionLevel, milestones: &[Milestone]) {
    assert!(
        !method_met(instrument, level, milestones),
        "{instrument:?} {level:?} cannot be verified by {milestones:?}"
    );
    for milestone in milestones
        .iter()
        .filter(|milestone| !milestone.is_verifiable())
    {
        assert!(
            method_progress(instrument, level, &[*milestone]) <= 0.0,
            "{instrument:?} {level:?} should gain nothing from {milestone:?}"
        );
    }
}

fn assert_needs_every_milestone(milestones: &[Milestone], suffices: impl Fn(&[Milestone]) -> bool) {
    if milestones.iter().any(Milestone::is_verifiable) {
        assert!(suffices(milestones), "{milestones:?} should be enough");
    }
    for one_short in each_one_short(milestones) {
        assert!(!suffices(&one_short), "{one_short:?} should not be enough");
    }
}

fn each_one_short(milestones: &[Milestone]) -> Vec<Vec<Milestone>> {
    let mut variations = Vec::new();
    for (index, milestone) in milestones.iter().enumerate() {
        for short in milestone.one_short() {
            let mut reached = milestones.to_vec();
            reached.splice(index..=index, [short]);
            variations.push(reached);
        }
    }

    variations
}

fn method_met(instrument: &Instrument, level: ProgressionLevel, reached: &[Milestone]) -> bool {
    let assessment = assess_before(level, instrument, reached);

    requirement_for(level, &assessment).method_met
}

fn method_progress(instrument: &Instrument, level: ProgressionLevel, reached: &[Milestone]) -> f64 {
    assess_before(level, instrument, reached).method_relative_percent
}

fn assess_before(
    level: ProgressionLevel,
    instrument: &Instrument,
    reached: &[Milestone],
) -> ProgressAssessment {
    let current_level = match level {
        YouthService => MusicianLevel::Practice,
        OfficialService => MusicianLevel::YouthService,
        Officialized => MusicianLevel::OfficialService,
        other => panic!("no sheet covers {other:?}"),
    };
    let lessons = StudentLessons {
        method: reached.iter().map(Milestone::lesson_reaching_it).collect(),
        ..StudentLessons::default()
    };

    assess(current_level, instrument, lessons)
}

fn requirement_for(level: ProgressionLevel, assessment: &ProgressAssessment) -> RequirementStatus {
    assessment
        .checkpoints
        .iter()
        .find(|checkpoint| checkpoint.level == level)
        .unwrap()
        .requirement
        .clone()
}

fn assess(
    level: MusicianLevel,
    instrument: &Instrument,
    lessons: StudentLessons,
) -> ProgressAssessment {
    match outcome_for(level, instrument, lessons) {
        Ok(ProgressOutcome::Assessed(assessment)) => assessment,
        other => panic!("{instrument:?} should be assessed, got {other:?}"),
    }
}

fn outcome_for(
    level: MusicianLevel,
    instrument: &Instrument,
    lessons: StudentLessons,
) -> Result<ProgressOutcome, AssessStudentProgressError> {
    let sam = Arc::new(FakeSam {
        profile: MusicianProfile {
            level,
            instrument: Some(instrument.clone()),
        },
        lessons,
    });

    AssessStudentProgressUseCase::new(sam.clone(), sam)
        .execute(&StudentId::new("500132".to_owned()))
}

struct FakeSam {
    profile: MusicianProfile,
    lessons: StudentLessons,
}

impl MusicianProfileGateway for FakeSam {
    fn get_by_id(&self, _: &StudentId) -> Result<StudentProfile, MusicianProfileGatewayError> {
        Ok(StudentProfile::Musician(self.profile.clone()))
    }
}

impl StudentLessonsGateway for FakeSam {
    fn get_all_for_student_with_id(
        &self,
        _: &StudentId,
    ) -> Result<StudentLessons, StudentLessonsGatewayError> {
        Ok(self.lessons.clone())
    }
}

const fn page(book: MethodBook, page: u32) -> Milestone {
    Milestone {
        book,
        target: Target::Page(page),
    }
}

const fn lesson(book: MethodBook, lesson: u32) -> Milestone {
    Milestone {
        book,
        target: Target::Lesson(lesson),
    }
}

const fn page_and_lesson(book: MethodBook, page: u32, lesson: u32) -> Milestone {
    Milestone {
        book,
        target: Target::PageAndLesson(page, lesson),
    }
}

const fn phase(book: MethodBook, phase: u32) -> Milestone {
    Milestone {
        book,
        target: Target::Phase(phase),
    }
}

/// A milestone the recorded lessons cannot show as reached, such as a completed book.
const fn unverifiable(book: MethodBook) -> Milestone {
    Milestone {
        book,
        target: Target::Unverifiable,
    }
}

#[derive(Clone, Copy, Debug)]
struct Milestone {
    book: MethodBook,
    target: Target,
}

#[derive(Clone, Copy, Debug)]
enum Target {
    Page(u32),
    Lesson(u32),
    PageAndLesson(u32, u32),
    Phase(u32),
    Unverifiable,
}

impl Milestone {
    const fn is_verifiable(&self) -> bool {
        !matches!(self.target, Target::Unverifiable)
    }

    fn one_short(&self) -> Vec<Self> {
        let targets = match self.target {
            Target::Page(page) => vec![Target::Page(page.saturating_sub(1))],
            Target::Lesson(lesson) => vec![Target::Lesson(lesson.saturating_sub(1))],
            Target::PageAndLesson(page, lesson) => vec![
                Target::PageAndLesson(page.saturating_sub(1), lesson),
                Target::PageAndLesson(page, lesson.saturating_sub(1)),
            ],
            Target::Phase(phase) => vec![Target::Phase(phase.saturating_sub(1))],
            Target::Unverifiable => vec![],
        };

        targets
            .into_iter()
            .map(|target| Self { target, ..*self })
            .collect()
    }

    fn lesson_reaching_it(&self) -> Lesson {
        let in_book = Lesson {
            method_books: vec![self.book],
            ..Lesson::default()
        };

        match self.target {
            Target::Page(page) => Lesson {
                page: at(page),
                ..in_book
            },
            Target::Lesson(lesson) => Lesson {
                lesson: at(lesson),
                ..in_book
            },
            Target::PageAndLesson(page, lesson) => Lesson {
                page: at(page),
                lesson: at(lesson),
                ..in_book
            },
            Target::Phase(phase) => Lesson {
                phase: at(phase),
                ..in_book
            },
            Target::Unverifiable => Lesson {
                page: at(BEYOND_ANY_BOOK),
                lesson: at(BEYOND_ANY_BOOK),
                phase: at(BEYOND_ANY_BOOK),
                ..in_book
            },
        }
    }
}

#[allow(clippy::unnecessary_wraps)] // a lesson may leave any of its positions unrecorded
fn at(position: u32) -> Option<Range> {
    Some(Range::single(position.to_string()))
}

#![allow(clippy::panic)]

use std::sync::Arc;

use lib_student::{
    AssessError, AssessStudentProgressError, AssessStudentProgressUseCase, CheckpointStatus,
    Instrument, Lesson, MethodBook, MusicianLevel, MusicianProfile, MusicianProfileGateway,
    MusicianProfileGatewayError, ProgressAssessment, ProgressOutcome, ProgressionLevel, Range,
    StudentId, StudentLessons, StudentLessonsGateway, StudentLessonsGatewayError, StudentProfile,
};
use pretty_assertions::assert_eq;

const STUDENT_ID: &str = "500132";
const JOURNEY: [ProgressionLevel; 5] = [
    ProgressionLevel::Candidate,
    ProgressionLevel::Practice,
    ProgressionLevel::YouthService,
    ProgressionLevel::OfficialService,
    ProgressionLevel::Officialized,
];

#[test]
fn a_student_who_is_not_a_musician_has_no_progress_to_assess() {
    let result = assess_given(Ok(StudentProfile::NotAMusician), Err(connection_refused()));

    assert_eq!(result, Ok(ProgressOutcome::NotAMusician));
}

#[test]
fn a_musician_without_an_instrument_has_no_progress_to_assess() {
    let result = assess_given(
        Ok(musician(MusicianLevel::Candidate, None)),
        Err(connection_refused()),
    );

    assert_eq!(result, Ok(ProgressOutcome::NoInstrumentAssigned));
}

#[test]
fn an_unknown_level_is_reported_as_sam_wrote_it() {
    let exotic = MusicianLevel::Unknown("EXÓTICO".to_owned());

    let result = assess_given(
        Ok(musician(exotic, Some(Instrument::Violin))),
        Ok(StudentLessons::default()),
    );

    assert_eq!(
        result,
        Ok(ProgressOutcome::UnknownLevel("EXÓTICO".to_owned()))
    );
}

#[test]
fn an_instrument_without_published_requirements_cannot_be_assessed() {
    let result = assess_given(
        Ok(musician(
            MusicianLevel::Candidate,
            Some(Instrument::AltoClarinet),
        )),
        Ok(StudentLessons::default()),
    );

    assert_eq!(
        result,
        Err(AssessStudentProgressError::Assessment(
            AssessError::UnpublishedRequirements(Instrument::AltoClarinet)
        ))
    );
}

#[test]
fn a_profile_that_cannot_be_retrieved_fails_the_assessment_with_the_reason() {
    let session_expired = MusicianProfileGatewayError::SessionExpired {
        details: "Session expired".to_owned(),
    };

    let result = assess_given(Err(session_expired.clone()), Ok(StudentLessons::default()));

    assert_eq!(
        result,
        Err(AssessStudentProgressError::Profile(session_expired))
    );
}

#[test]
fn lessons_that_cannot_be_retrieved_fail_the_assessment_with_the_reason() {
    let result = assess_given(
        Ok(musician(MusicianLevel::Candidate, Some(Instrument::Violin))),
        Err(connection_refused()),
    );

    assert_eq!(
        result,
        Err(AssessStudentProgressError::Lessons(connection_refused()))
    );
}

#[test]
fn the_assigned_level_and_every_level_below_it_are_achieved() {
    for (assigned, checkpoints_reached) in [
        (MusicianLevel::Candidate, 1),
        (MusicianLevel::Practice, 2),
        (MusicianLevel::YouthServicePractice, 3),
        (MusicianLevel::YouthService, 3),
        (MusicianLevel::OfficialService, 4),
        (MusicianLevel::Officialized, 5),
    ] {
        let assessment = assess(assigned.clone(), Instrument::Violin, &[], &[]);

        let (achieved, ahead) = JOURNEY.split_at(checkpoints_reached);
        assert_eq!(
            levels_with(CheckpointStatus::Achieved, &assessment),
            achieved,
            "{assigned:?}"
        );
        assert_eq!(
            levels_with(CheckpointStatus::Pending, &assessment),
            ahead,
            "{assigned:?}"
        );
    }
}

#[test]
fn meeting_the_requirements_of_a_level_ahead_makes_it_ready_for_the_exam() {
    let assessment = assess(
        MusicianLevel::Candidate,
        Instrument::Violin,
        &[msa_phase(12)],
        &[page(MethodBook::Laoureux1, 35)],
    );

    assert_eq!(
        levels_with(CheckpointStatus::ReadyForExam, &assessment),
        [ProgressionLevel::YouthService]
    );
}

#[test]
fn msa_or_method_alone_does_not_make_a_level_ready_for_the_exam() {
    let msa_only = candidate_on_violin(&[msa_phase(12)], &[]);
    let method_only = candidate_on_violin(&[], &[page(MethodBook::Laoureux1, 35)]);

    assert_eq!(levels_with(CheckpointStatus::ReadyForExam, &msa_only), []);
    assert_eq!(
        levels_with(CheckpointStatus::ReadyForExam, &method_only),
        []
    );
}

#[test]
fn an_achieved_level_is_not_ready_for_the_exam_again() {
    let assessment = assess(
        MusicianLevel::YouthService,
        Instrument::Violin,
        &[msa_phase(12)],
        &[page(MethodBook::Laoureux1, 35)],
    );

    assert_eq!(levels_with(CheckpointStatus::ReadyForExam, &assessment), []);
}

#[test]
fn a_candidate_without_lessons_has_covered_one_of_the_five_checkpoints() {
    let assessment = candidate_on_violin(&[], &[]);

    assert_percent(assessment.msa_relative_percent, 0.0);
    assert_percent(assessment.method_relative_percent, 0.0);
    assert_percent(assessment.overall_checkpoint_percent, 20.0);
}

#[test]
fn an_officialized_musician_has_completed_the_whole_journey() {
    let assessment = assess(MusicianLevel::Officialized, Instrument::Violin, &[], &[]);

    assert_eq!(assessment.next_level, None);
    assert_percent(assessment.combined_percent, 100.0);
    assert_percent(assessment.overall_checkpoint_percent, 100.0);
}

#[test]
fn a_candidate_is_measured_against_the_youth_meeting() {
    let assessment = candidate_on_violin(&[], &[]);

    assert_eq!(assessment.next_level, Some(ProgressionLevel::YouthService));
}

#[test]
fn msa_progress_is_the_share_of_the_required_phase_reached() {
    let assessment = candidate_on_violin(&[msa_phase(3)], &[]);

    assert_percent(assessment.msa_relative_percent, 25.0);
}

#[test]
fn progress_past_the_requirement_is_still_one_hundred_percent() {
    let assessment = candidate_on_violin(&[msa_phase(14)], &[]);

    assert_percent(assessment.msa_relative_percent, 100.0);
}

#[test]
fn combined_progress_is_the_average_of_msa_and_method() {
    let assessment = candidate_on_violin(&[msa_phase(6)], &[]);

    assert_percent(assessment.msa_relative_percent, 50.0);
    assert_percent(assessment.method_relative_percent, 0.0);
    assert_percent(assessment.combined_percent, 25.0);
}

#[test]
fn overall_progress_adds_the_share_of_the_next_checkpoint_already_covered() {
    let assessment = candidate_on_violin(&[msa_phase(6)], &[]);

    assert_percent(assessment.combined_percent, 25.0);
    assert_percent(assessment.overall_checkpoint_percent, 20.0 + 5.0);
}

#[test]
fn the_furthest_lesson_counts_not_the_latest() {
    let assessment = candidate_on_violin(&[msa_phase(3), msa_phase(6), msa_phase(4)], &[]);

    assert_percent(assessment.msa_relative_percent, 50.0);
}

#[test]
fn a_range_counts_up_to_its_upper_bound() {
    let from_phase_3_to_6 = Lesson {
        phase: Some(Range::new("3".to_owned(), "6".to_owned())),
        ..Lesson::default()
    };

    let assessment = candidate_on_violin(&[from_phase_3_to_6], &[]);

    assert_percent(assessment.msa_relative_percent, 50.0);
}

#[test]
fn lessons_without_recorded_progress_contribute_nothing() {
    let assessment = candidate_on_violin(&[Lesson::default()], &[Lesson::default()]);

    assert_percent(assessment.combined_percent, 0.0);
}

#[test]
fn unreadable_progress_contributes_nothing() {
    let unreadable = Lesson {
        phase: Some(Range::single("abc".to_owned())),
        ..Lesson::default()
    };

    let assessment = candidate_on_violin(&[unreadable], &[]);

    assert_percent(assessment.msa_relative_percent, 0.0);
}

#[test]
fn a_method_lesson_counts_only_toward_the_book_it_was_recorded_in() {
    let required_book = candidate_on_violin(&[], &[page(MethodBook::Laoureux1, 35)]);
    let other_book = candidate_on_violin(&[], &[page(MethodBook::Galli, 35)]);

    assert_percent(required_book.method_relative_percent, 100.0);
    assert_percent(other_book.method_relative_percent, 0.0);
}

#[test]
fn a_lesson_that_may_belong_to_several_books_counts_toward_each() {
    let either_book = Lesson {
        method_books: vec![MethodBook::Galli, MethodBook::Laoureux1],
        ..page(MethodBook::Laoureux1, 35)
    };

    let assessment = candidate_on_violin(&[], &[either_book]);

    assert_percent(assessment.method_relative_percent, 100.0);
}

#[test]
fn an_alternatives_progress_is_the_average_of_its_books() {
    let half_of_one_of_two_books = [lesson(MethodBook::BeginningStringsViola, 3)];

    let assessment = assess(
        MusicianLevel::Candidate,
        Instrument::Viola,
        &[],
        &half_of_one_of_two_books,
    );

    assert_percent(assessment.method_relative_percent, 25.0);
}

#[test]
fn the_alternative_the_student_is_furthest_in_counts() {
    let a_fifth_of_one_book = page(MethodBook::Laoureux1, 7);
    let half_of_another = page(MethodBook::BrittenViolin1, 20);

    let assessment = candidate_on_violin(&[], &[a_fifth_of_one_book, half_of_another]);

    assert_percent(assessment.method_relative_percent, 50.0);
}

fn candidate_on_violin(msa: &[Lesson], method: &[Lesson]) -> ProgressAssessment {
    assess(MusicianLevel::Candidate, Instrument::Violin, msa, method)
}

fn assess(
    level: MusicianLevel,
    instrument: Instrument,
    msa: &[Lesson],
    method: &[Lesson],
) -> ProgressAssessment {
    let lessons = StudentLessons {
        msa: msa.to_vec(),
        method: method.to_vec(),
    };

    match assess_given(Ok(musician(level, Some(instrument))), Ok(lessons)) {
        Ok(ProgressOutcome::Assessed(assessment)) => assessment,
        other => panic!("the progress should be assessed, got {other:?}"),
    }
}

fn assess_given(
    profile: Result<StudentProfile, MusicianProfileGatewayError>,
    lessons: Result<StudentLessons, StudentLessonsGatewayError>,
) -> Result<ProgressOutcome, AssessStudentProgressError> {
    let sam = Arc::new(FakeSam { profile, lessons });

    AssessStudentProgressUseCase::new(sam.clone(), sam)
        .execute(&StudentId::new(STUDENT_ID.to_owned()))
}

/// Knows a single student: asking for any other is a mistake in the code under test.
struct FakeSam {
    profile: Result<StudentProfile, MusicianProfileGatewayError>,
    lessons: Result<StudentLessons, StudentLessonsGatewayError>,
}

impl MusicianProfileGateway for FakeSam {
    fn get_by_id(&self, id: &StudentId) -> Result<StudentProfile, MusicianProfileGatewayError> {
        assert_eq!(id, &StudentId::new(STUDENT_ID.to_owned()));
        self.profile.clone()
    }
}

impl StudentLessonsGateway for FakeSam {
    fn get_all_for_student_with_id(
        &self,
        id: &StudentId,
    ) -> Result<StudentLessons, StudentLessonsGatewayError> {
        assert_eq!(id, &StudentId::new(STUDENT_ID.to_owned()));
        self.lessons.clone()
    }
}

const fn musician(level: MusicianLevel, instrument: Option<Instrument>) -> StudentProfile {
    StudentProfile::Musician(MusicianProfile { level, instrument })
}

fn connection_refused() -> StudentLessonsGatewayError {
    StudentLessonsGatewayError::Transient {
        details: "connection refused".to_owned(),
    }
}

fn msa_phase(phase: u32) -> Lesson {
    Lesson {
        phase: Some(Range::single(phase.to_string())),
        ..Lesson::default()
    }
}

fn page(book: MethodBook, page: u32) -> Lesson {
    Lesson {
        method_books: vec![book],
        page: Some(Range::single(page.to_string())),
        ..Lesson::default()
    }
}

fn lesson(book: MethodBook, lesson: u32) -> Lesson {
    Lesson {
        method_books: vec![book],
        lesson: Some(Range::single(lesson.to_string())),
        ..Lesson::default()
    }
}

fn levels_with(status: CheckpointStatus, assessment: &ProgressAssessment) -> Vec<ProgressionLevel> {
    assessment
        .checkpoints
        .iter()
        .filter(|checkpoint| checkpoint.status == status)
        .map(|checkpoint| checkpoint.level)
        .collect()
}

fn assert_percent(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "expected {expected}%, got {actual}%"
    );
}

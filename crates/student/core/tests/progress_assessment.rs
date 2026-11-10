use pretty_assertions::assert_eq;
use student::domain::entities::{
    AssessError, Checkpoint, CheckpointStatus, Instrument, Lesson, MethodBook, MusicianLevel,
    ProgressAssessment, ProgressionLevel,
};
use student::domain::services::assess;

#[path = "support/helpers.rs"]
mod support;
use support::{checkpoint, method_lesson, method_lesson_in, method_phase_lesson, msa_lesson};

#[test]
fn a_candidate_without_lessons_has_only_the_first_checkpoint() {
    let assessment: ProgressAssessment =
        assess(&MusicianLevel::Candidate, Instrument::Violin, &[], &[]).unwrap();

    assert_eq!(
        checkpoint(&assessment, ProgressionLevel::Candidate)
            .unwrap()
            .status,
        CheckpointStatus::Achieved
    );
    assert!(
        !assessment
            .checkpoints
            .iter()
            .any(|c| c.status == CheckpointStatus::ReadyForExam)
    );
    assert!((assessment.overall_checkpoint_percent - 20.0).abs() < 0.1);
    assert!(
        is_about(assessment.msa_relative_percent, 0.0),
        "got {}",
        assessment.msa_relative_percent
    );
    assert!(
        is_about(assessment.method_relative_percent, 0.0),
        "got {}",
        assessment.method_relative_percent
    );
}

#[test]
fn the_assigned_level_and_every_level_below_it_are_achieved() {
    let assessment: ProgressAssessment = assess(
        &MusicianLevel::YouthService,
        Instrument::Violin,
        &[msa_lesson("3", "3")],
        &[method_lesson("10", "20")],
    )
    .unwrap();

    let statuses: Vec<(ProgressionLevel, CheckpointStatus)> = assessment
        .checkpoints
        .iter()
        .map(|c| (c.level, c.status))
        .collect();

    assert_eq!(
        statuses,
        vec![
            (ProgressionLevel::Candidate, CheckpointStatus::Achieved),
            (ProgressionLevel::Practice, CheckpointStatus::Achieved),
            (ProgressionLevel::YouthService, CheckpointStatus::Achieved),
            (ProgressionLevel::OfficialService, CheckpointStatus::Pending),
            (ProgressionLevel::Officialized, CheckpointStatus::Pending),
        ]
    );
}

#[test]
fn a_musician_rehearsing_at_the_youth_meeting_has_reached_the_youth_meeting() {
    let assessment: ProgressAssessment = assess(
        &MusicianLevel::YouthServicePractice,
        Instrument::Violin,
        &[],
        &[],
    )
    .unwrap();

    let statuses: Vec<(ProgressionLevel, CheckpointStatus)> = assessment
        .checkpoints
        .iter()
        .map(|c| (c.level, c.status))
        .collect();

    assert_eq!(
        statuses,
        vec![
            (ProgressionLevel::Candidate, CheckpointStatus::Achieved),
            (ProgressionLevel::Practice, CheckpointStatus::Achieved),
            (ProgressionLevel::YouthService, CheckpointStatus::Achieved),
            (ProgressionLevel::OfficialService, CheckpointStatus::Pending),
            (ProgressionLevel::Officialized, CheckpointStatus::Pending),
        ]
    );
}

#[test]
fn a_musician_in_practice_has_reached_practice_but_not_the_youth_meeting() {
    let assessment: ProgressAssessment =
        assess(&MusicianLevel::Practice, Instrument::Violin, &[], &[]).unwrap();

    let statuses: Vec<(ProgressionLevel, CheckpointStatus)> = assessment
        .checkpoints
        .iter()
        .map(|c| (c.level, c.status))
        .collect();

    assert_eq!(
        statuses,
        vec![
            (ProgressionLevel::Candidate, CheckpointStatus::Achieved),
            (ProgressionLevel::Practice, CheckpointStatus::Achieved),
            (ProgressionLevel::YouthService, CheckpointStatus::Pending),
            (ProgressionLevel::OfficialService, CheckpointStatus::Pending),
            (ProgressionLevel::Officialized, CheckpointStatus::Pending),
        ]
    );
}

#[test]
fn meeting_a_higher_levels_requirements_makes_it_ready_for_the_exam() {
    let assessment: ProgressAssessment = assess(
        &MusicianLevel::Candidate,
        Instrument::Violin,
        &[msa_lesson("12", "12")],
        &[
            method_lesson_in(MethodBook::Ccb, "46", "113"),
            method_lesson_in(MethodBook::HansSitt1, "0", "6"),
        ],
    )
    .unwrap();

    let practice: &Checkpoint = checkpoint(&assessment, ProgressionLevel::Practice).unwrap();
    assert_eq!(practice.status, CheckpointStatus::Pending);

    let youth_service: &Checkpoint =
        checkpoint(&assessment, ProgressionLevel::YouthService).unwrap();
    assert_eq!(youth_service.status, CheckpointStatus::ReadyForExam);
}

#[test]
fn an_achieved_level_is_not_ready_for_the_exam_again() {
    let assessment: ProgressAssessment = assess(
        &MusicianLevel::YouthService,
        Instrument::Violin,
        &[msa_lesson("12", "12")],
        &[method_lesson("46", "113")],
    )
    .unwrap();

    assert_eq!(
        checkpoint(&assessment, ProgressionLevel::YouthService)
            .unwrap()
            .status,
        CheckpointStatus::Achieved
    );
}

#[test]
fn the_best_alternative_counts_even_when_it_is_not_the_first_listed() {
    let assessment: ProgressAssessment = candidate_on(
        Instrument::Violin,
        &[method_lesson_in(MethodBook::HansSitt1, "0", "6")],
    )
    .unwrap();

    assert!(assessment.method_relative_percent > 40.0);
}

#[test]
fn official_service_needs_msa_phase_16() {
    let assessment: ProgressAssessment = assess(
        &MusicianLevel::YouthService,
        Instrument::Violin,
        &[msa_lesson("15", "16")],
        &[
            method_lesson_in(MethodBook::Ccb, "67", "162"),
            method_lesson_in(MethodBook::HansSitt1, "0", "14"),
        ],
    )
    .unwrap();

    assert_eq!(
        checkpoint(&assessment, ProgressionLevel::OfficialService)
            .unwrap()
            .status,
        CheckpointStatus::ReadyForExam
    );
}

#[test]
fn officialization_cannot_be_verified_from_the_lessons_alone() {
    let assessment: ProgressAssessment = assess(
        &MusicianLevel::OfficialService,
        Instrument::Violin,
        &[msa_lesson("16", "16")],
        &[
            method_lesson_in(MethodBook::Laoureux1, "999", "999"),
            method_lesson_in(MethodBook::Laoureux3, "999", "999"),
            method_lesson_in(MethodBook::Ccb, "999", "999"),
            method_lesson_in(MethodBook::HansSitt1, "999", "999"),
            method_lesson_in(MethodBook::BrittenViolin1, "999", "999"),
        ],
    )
    .unwrap();

    let officialized: &Checkpoint =
        checkpoint(&assessment, ProgressionLevel::Officialized).unwrap();

    assert_eq!(officialized.status, CheckpointStatus::Pending);
    assert!(!officialized.requirement.method_met);
}

#[test]
fn an_officialized_musician_has_completed_the_whole_journey() {
    let assessment: ProgressAssessment =
        assess(&MusicianLevel::Officialized, Instrument::Violin, &[], &[]).unwrap();

    assert!(
        assessment
            .checkpoints
            .iter()
            .all(|c| c.status == CheckpointStatus::Achieved)
    );
    assert_eq!(assessment.next_level, None);
    assert!((assessment.overall_checkpoint_percent - 100.0).abs() < f64::EPSILON);
    assert!((assessment.combined_percent - 100.0).abs() < f64::EPSILON);
}

#[test]
fn lessons_without_recorded_progress_contribute_nothing() {
    let assessment: ProgressAssessment = assess(
        &MusicianLevel::Candidate,
        Instrument::Violin,
        &[Lesson::default()],
        &[Lesson::default()],
    )
    .unwrap();

    assert!(
        is_about(assessment.msa_relative_percent, 0.0),
        "got {}",
        assessment.msa_relative_percent
    );
    assert!(
        is_about(assessment.method_relative_percent, 0.0),
        "got {}",
        assessment.method_relative_percent
    );
    assert!(
        is_about(assessment.combined_percent, 0.0),
        "got {}",
        assessment.combined_percent
    );
}

#[test]
fn unreadable_progress_contributes_nothing() {
    let assessment: ProgressAssessment = assess(
        &MusicianLevel::Candidate,
        Instrument::Violin,
        &[msa_lesson("abc", "def")],
        &[],
    )
    .unwrap();

    assert!(
        is_about(assessment.msa_relative_percent, 0.0),
        "got {}",
        assessment.msa_relative_percent
    );
}

#[test]
fn the_furthest_lesson_counts_not_the_latest() {
    let assessment: ProgressAssessment = assess(
        &MusicianLevel::Candidate,
        Instrument::Violin,
        &[
            msa_lesson("3", "3"),
            msa_lesson("14", "14"),
            msa_lesson("7", "7"),
        ],
        &[],
    )
    .unwrap();

    assert!((assessment.msa_relative_percent - 100.0).abs() < 0.1);
    assert_eq!(assessment.next_level, Some(ProgressionLevel::YouthService));
}

#[test]
fn a_range_counts_up_to_its_upper_bound() {
    let assessment: ProgressAssessment = assess(
        &MusicianLevel::Candidate,
        Instrument::Violin,
        &[msa_lesson("11", "13")],
        &[],
    )
    .unwrap();

    assert!((assessment.msa_relative_percent - 100.0).abs() < 0.1);
}

#[test]
fn msa_progress_is_the_share_of_the_required_phase_reached() {
    let assessment: ProgressAssessment = assess(
        &MusicianLevel::Candidate,
        Instrument::Violin,
        &[msa_lesson("8", "8")],
        &[],
    )
    .unwrap();

    assert!((assessment.msa_relative_percent - 66.6).abs() < 0.5);
}

#[test]
fn overall_progress_adds_the_share_of_the_next_level_already_covered() {
    let assessment: ProgressAssessment = assess(
        &MusicianLevel::Candidate,
        Instrument::Violin,
        &[msa_lesson("6", "6")],
        &[],
    )
    .unwrap();

    assert!(
        is_about(assessment.combined_percent, 25.0),
        "got {}",
        assessment.combined_percent
    );
    assert!(
        is_about(assessment.overall_checkpoint_percent, 25.0),
        "got {}",
        assessment.overall_checkpoint_percent
    );
}

#[test]
fn an_unknown_level_cannot_be_assessed() {
    let result: Result<ProgressAssessment, AssessError> = assess(
        &MusicianLevel::Unknown("EXÓTICO".to_owned()),
        Instrument::Violin,
        &[msa_lesson("16", "16")],
        &[method_lesson("80", "214")],
    );

    assert_eq!(result, Err(AssessError::UnknownLevel("EXÓTICO".to_owned())));
}

#[test]
fn an_unknown_level_explains_itself_with_what_sam_wrote() {
    let error: AssessError = AssessError::UnknownLevel("EXÓTICO".to_owned());

    assert_eq!(error.to_string(), "unrecognized musician level \"EXÓTICO\"");
}

#[test]
fn an_instrument_without_published_requirements_cannot_be_assessed() {
    let result: Result<ProgressAssessment, AssessError> = assess(
        &MusicianLevel::Candidate,
        Instrument::AltoClarinet,
        &[],
        &[],
    );

    assert_eq!(
        result,
        Err(AssessError::UnpublishedRequirements(
            Instrument::AltoClarinet
        ))
    );
}

#[test]
fn a_method_lesson_counts_only_toward_the_book_it_was_recorded_in() {
    let right_book: ProgressAssessment = candidate_on(
        Instrument::Violin,
        &[method_lesson_in(MethodBook::Laoureux1, "35", "0")],
    )
    .unwrap();
    let other_book: ProgressAssessment = candidate_on(
        Instrument::Violin,
        &[method_lesson_in(MethodBook::Galli, "35", "0")],
    )
    .unwrap();

    assert_eq!(meets_youth_service_method(&right_book), Some(true));
    assert_eq!(meets_youth_service_method(&other_book), Some(false));
    assert!(
        is_about(other_book.method_relative_percent, 0.0),
        "got {}",
        other_book.method_relative_percent
    );
}

#[test]
fn a_lesson_that_may_belong_to_several_books_counts_toward_each() {
    let dotzauer_of_either_volume: Lesson = Lesson {
        method_books: vec![MethodBook::Dotzauer1, MethodBook::Dotzauer2],
        ..method_lesson_in(MethodBook::Dotzauer1, "34", "80")
    };

    let assessment: ProgressAssessment = candidate_on(
        Instrument::Cello,
        &[
            method_lesson_in(MethodBook::BeginningStringsCello, "0", "6"),
            dotzauer_of_either_volume,
        ],
    )
    .unwrap();

    assert_eq!(meets_youth_service_method(&assessment), Some(true));
}

#[test]
fn a_page_milestone_is_met_from_the_target_page_on() {
    let at_target: ProgressAssessment = candidate_on(
        Instrument::Flute,
        &[method_lesson_in(MethodBook::Galli, "41", "0")],
    )
    .unwrap();
    let one_short: ProgressAssessment = candidate_on(
        Instrument::Flute,
        &[method_lesson_in(MethodBook::Galli, "40", "0")],
    )
    .unwrap();

    assert_eq!(meets_youth_service_method(&at_target), Some(true));
    assert_eq!(meets_youth_service_method(&one_short), Some(false));
}

#[test]
fn a_lesson_milestone_is_met_from_the_target_lesson_on() {
    let at_target: ProgressAssessment = candidate_on(
        Instrument::Flute,
        &[method_lesson_in(MethodBook::Pares, "0", "41")],
    )
    .unwrap();
    let one_short: ProgressAssessment = candidate_on(
        Instrument::Flute,
        &[method_lesson_in(MethodBook::Pares, "0", "40")],
    )
    .unwrap();

    assert_eq!(meets_youth_service_method(&at_target), Some(true));
    assert_eq!(meets_youth_service_method(&one_short), Some(false));
}

#[test]
fn a_phase_milestone_is_met_from_the_target_phase_on() {
    let at_target: ProgressAssessment = candidate_on(
        Instrument::Flute,
        &[phase_lesson_in(MethodBook::AlmeidaDiasFlute, "13")],
    )
    .unwrap();
    let one_short: ProgressAssessment = candidate_on(
        Instrument::Flute,
        &[phase_lesson_in(MethodBook::AlmeidaDiasFlute, "12")],
    )
    .unwrap();

    assert_eq!(meets_youth_service_method(&at_target), Some(true));
    assert_eq!(meets_youth_service_method(&one_short), Some(false));
}

#[test]
fn a_phase_counts_only_toward_the_book_it_was_recorded_in() {
    let assessment: ProgressAssessment = candidate_on(
        Instrument::Flute,
        &[phase_lesson_in(MethodBook::Galli, "13")],
    )
    .unwrap();

    assert_eq!(meets_youth_service_method(&assessment), Some(false));
}

#[test]
fn a_page_and_lesson_milestone_needs_both_targets_reached() {
    let both: ProgressAssessment = candidate_on(
        Instrument::Cello,
        &beginning_strings_and_dotzauer("34", "80"),
    )
    .unwrap();
    let page_only: ProgressAssessment = candidate_on(
        Instrument::Cello,
        &beginning_strings_and_dotzauer("34", "79"),
    )
    .unwrap();
    let lesson_only: ProgressAssessment = candidate_on(
        Instrument::Cello,
        &beginning_strings_and_dotzauer("33", "80"),
    )
    .unwrap();

    assert_eq!(meets_youth_service_method(&both), Some(true));
    assert_eq!(
        meets_youth_service_method(&page_only),
        Some(false),
        "the page alone is not enough"
    );
    assert_eq!(
        meets_youth_service_method(&lesson_only),
        Some(false),
        "the lesson alone is not enough"
    );
}

#[test]
fn milestones_that_the_lessons_cannot_measure_are_never_met_and_add_no_progress() {
    let far_along: [Lesson; 1] = [method_lesson_in(MethodBook::RubankTrumpet, "999", "999")];

    let complete: ProgressAssessment = candidate_on(Instrument::Trumpet, &far_along).unwrap();

    assert_eq!(meets_youth_service_method(&complete), Some(false));
    assert!(
        is_about(complete.method_relative_percent, 0.0),
        "got {}",
        complete.method_relative_percent
    );

    let module: ProgressAssessment = candidate_on(
        Instrument::Bassoon,
        &[method_lesson_in(MethodBook::Weissenborn, "0", "999")],
    )
    .unwrap();
    assert_eq!(meets_youth_service_method(&module), Some(false));

    let exercise_range: ProgressAssessment = assess(
        &MusicianLevel::YouthService,
        Instrument::Trumpet,
        &[msa_lesson("16", "16")],
        &[method_lesson_in(MethodBook::Getchel2, "0", "999")],
    )
    .unwrap();

    assert!(
        !checkpoint(&exercise_range, ProgressionLevel::OfficialService)
            .unwrap()
            .requirement
            .method_met
    );
}

#[test]
fn an_alternative_is_met_only_when_every_component_is() {
    let both: ProgressAssessment =
        candidate_on(Instrument::Viola, &beginning_strings_and_volmer("6", "31")).unwrap();
    let page_short: ProgressAssessment =
        candidate_on(Instrument::Viola, &beginning_strings_and_volmer("6", "30")).unwrap();
    let lesson_short: ProgressAssessment =
        candidate_on(Instrument::Viola, &beginning_strings_and_volmer("5", "31")).unwrap();

    assert_eq!(meets_youth_service_method(&both), Some(true));
    assert_eq!(meets_youth_service_method(&page_short), Some(false));
    assert_eq!(meets_youth_service_method(&lesson_short), Some(false));
}

#[test]
fn an_alternative_with_an_unmeasurable_component_is_never_met_but_its_measurable_part_counts() {
    let assessment: ProgressAssessment = candidate_on(
        Instrument::FrenchHorn,
        &[method_lesson_in(MethodBook::AlmeidaDiasHorn, "0", "73")],
    )
    .unwrap();

    assert_eq!(meets_youth_service_method(&assessment), Some(false));
    assert!(
        is_about(assessment.method_relative_percent, 100.0),
        "got {}",
        assessment.method_relative_percent
    );
}

#[test]
fn an_alternatives_progress_is_the_average_of_its_measurable_components() {
    let assessment: ProgressAssessment = candidate_on(
        Instrument::Viola,
        &[method_lesson_in(
            MethodBook::BeginningStringsViola,
            "0",
            "3",
        )],
    )
    .unwrap();

    assert!(
        is_about(assessment.method_relative_percent, 25.0),
        "got {}",
        assessment.method_relative_percent
    );
}

fn is_about(actual: f64, expected: f64) -> bool {
    (actual - expected).abs() < 1e-9
}

fn candidate_on(
    instrument: Instrument,
    method: &[Lesson],
) -> Result<ProgressAssessment, AssessError> {
    assess(&MusicianLevel::Candidate, instrument, &[], method)
}

fn meets_youth_service_method(assessment: &ProgressAssessment) -> Option<bool> {
    checkpoint(assessment, ProgressionLevel::YouthService)
        .map(|youth_service| youth_service.requirement.method_met)
}

fn phase_lesson_in(book: MethodBook, phase: &str) -> Lesson {
    Lesson {
        method_books: vec![book],
        ..method_phase_lesson(phase)
    }
}

fn beginning_strings_and_dotzauer(dotzauer_page: &str, dotzauer_lesson: &str) -> [Lesson; 2] {
    [
        method_lesson_in(MethodBook::BeginningStringsCello, "0", "6"),
        method_lesson_in(MethodBook::Dotzauer1, dotzauer_page, dotzauer_lesson),
    ]
}

fn beginning_strings_and_volmer(beginning_strings_lesson: &str, volmer_page: &str) -> [Lesson; 2] {
    [
        method_lesson_in(
            MethodBook::BeginningStringsViola,
            "0",
            beginning_strings_lesson,
        ),
        method_lesson_in(MethodBook::BertaVolmer1, volmer_page, "0"),
    ]
}

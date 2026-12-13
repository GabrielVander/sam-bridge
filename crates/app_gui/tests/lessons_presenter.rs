#![allow(clippy::panic, clippy::unwrap_used)]

use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use app_gui::errors::adapters::error_report::{ErrorKindDto, ErrorReportDto};
use app_gui::lessons::adapters::lesson::{ClefDto, DateDto};
use app_gui::lessons::adapters::lessons_presenter::{LessonsPresenter, LessonsUseCases};
use app_gui::lessons::adapters::lessons_state::{LessonItemDto, LessonKindDto, LessonsState};
use app_gui::lessons::adapters::progress::{
    CheckpointDto, CheckpointStatusDto, ProgressAssessmentDto, ProgressDto, ProgressionLevelDto,
};
use lib_student::{
    AssessStudentProgressUseCase, Clef, Instrument, Lesson, MethodBook, MusicianLevel,
    MusicianProfile, MusicianProfileGateway, MusicianProfileGatewayError, Range,
    RetrieveStudentLessonsUseCase, StudentId, StudentLessons, StudentLessonsGateway,
    StudentLessonsGatewayError, StudentProfile,
};
use pretty_assertions::assert_eq;

const STUDENT_ID: &str = "500132";
const REASON: &str = "what went wrong";
const SOON: Duration = Duration::from_secs(5);

#[test]
fn loading_starts_when_a_student_is_asked_for_and_lasts_until_sam_answers() {
    let (answer, answers) = mpsc::channel();
    let answers = Mutex::new(answers);
    let presenter = presenter_over(FakeSam {
        lessons: Box::new(move |_| answers.lock().unwrap().recv().unwrap()),
        ..FakeSam::default()
    });
    let states = states_of(&presenter);
    assert_eq!(states.recv(), Ok(LessonsState::Idle));

    thread::scope(|scope| {
        scope.spawn(|| presenter.load(STUDENT_ID.to_owned()));
        assert_eq!(states.recv(), Ok(LessonsState::Loading));

        answer.send(Ok(StudentLessons::default())).unwrap();
        assert_eq!(
            states.recv(),
            Ok(LessonsState::Loaded {
                msa: Vec::new(),
                method: Vec::new(),
                progress: ProgressDto::NotAMusician,
            })
        );
    });
}

#[test]
fn msa_and_method_lessons_stay_apart_with_everything_a_card_shows() {
    let (msa, method) = loaded_lessons(StudentLessons {
        msa: vec![Lesson {
            id: Some("1".to_owned()),
            date: chrono::NaiveDate::from_ymd_opt(2025, 9, 9),
            phase: Some(Range::new("4.5".to_owned(), "4.5".to_owned())),
            page: Some(Range::new("30".to_owned(), "34".to_owned())),
            lesson: Some(Range::new("7".to_owned(), "8".to_owned())),
            clef: Some(Clef::G),
            description: Some("desc".to_owned()),
            instructor: Some("instructor".to_owned()),
            method: Some("method".to_owned()),
            method_books: Vec::new(),
        }],
        method: vec![Lesson::default()],
    });

    assert_eq!(
        msa,
        [LessonItemDto {
            kind: LessonKindDto::Msa,
            date: Some(DateDto {
                year: 2025,
                month: 9,
                day: 9,
            }),
            phase: "4.5".to_owned(),
            page: "30 - 34".to_owned(),
            lesson: "7 - 8".to_owned(),
            clef: Some(ClefDto::G),
            description: "desc".to_owned(),
            instructor: "instructor".to_owned(),
            method: "method".to_owned(),
            has_notes: true,
        }]
    );
    assert_eq!(method, [empty_lesson(LessonKindDto::Method)]);
}

#[test]
fn a_lesson_has_notes_when_any_of_them_is_recorded() {
    let some = || Some("something".to_owned());
    let empty = || Some(String::new());

    for (lesson, has_notes) in [
        (
            Lesson {
                clef: Some(Clef::F),
                ..Lesson::default()
            },
            true,
        ),
        (
            Lesson {
                description: some(),
                ..Lesson::default()
            },
            true,
        ),
        (
            Lesson {
                instructor: some(),
                ..Lesson::default()
            },
            true,
        ),
        (
            Lesson {
                method: some(),
                ..Lesson::default()
            },
            false,
        ),
        (
            Lesson {
                description: empty(),
                instructor: empty(),
                ..Lesson::default()
            },
            false,
        ),
    ] {
        let (msa, _) = loaded_lessons(StudentLessons {
            msa: vec![lesson.clone()],
            method: Vec::new(),
        });

        let notes: Vec<_> = msa.iter().map(|lesson| lesson.has_notes).collect();
        assert_eq!(notes, [has_notes], "{lesson:?}");
    }
}

#[test]
fn failed_lessons_say_why_at_once_whatever_becomes_of_the_progress() {
    for (refusal, kind) in lessons_failures() {
        let (finish_progress, progress) = mpsc::channel();
        let progress = Mutex::new(progress);
        let presenter = presenter_over(FakeSam {
            lessons: Box::new(move |_| Err(refusal.clone())),
            profile: Box::new(move |_| progress.lock().unwrap().recv().unwrap()),
        });
        let states = states_of(&presenter);

        thread::scope(|scope| {
            scope.spawn(|| presenter.load(STUDENT_ID.to_owned()));
            assert_eq!(states.recv(), Ok(LessonsState::Idle));
            assert_eq!(states.recv(), Ok(LessonsState::Loading));
            let failure = states.recv_timeout(SOON);

            finish_progress
                .send(Ok(StudentProfile::NotAMusician))
                .unwrap();
            assert_eq!(
                failure,
                Ok(LessonsState::Failure {
                    report: report(kind)
                })
            );
        });
        assert_eq!(states.try_recv().ok(), None);
    }
}

fn assess_progress_of(profile: Result<StudentProfile, MusicianProfileGatewayError>) -> ProgressDto {
    assess_progress(profile, Ok(StudentLessons::default()))
}

/// Only the assessment sees these lessons, so a failure to read them reaches it.
fn assess_progress(
    profile: Result<StudentProfile, MusicianProfileGatewayError>,
    lessons: Result<StudentLessons, StudentLessonsGatewayError>,
) -> ProgressDto {
    let assessed = Arc::new(FakeSam {
        lessons: Box::new(move |_| lessons.clone()),
        profile: Box::new(move |_| profile.clone()),
    });
    let presenter = LessonsPresenter::new(LessonsUseCases {
        retrieve_student_lessons: RetrieveStudentLessonsUseCase::new(Arc::new(FakeSam::default())),
        assess_student_progress: AssessStudentProgressUseCase::new(assessed.clone(), assessed),
    });

    presenter.load(STUDENT_ID.to_owned());

    let state = presenter.states().current();
    let LessonsState::Loaded { progress, .. } = state else {
        panic!("the lessons should be loaded, got {state:?}");
    };
    progress
}

const fn violinist(level: MusicianLevel) -> StudentProfile {
    musician_profile(level, Some(Instrument::Violin))
}

const fn musician_profile(level: MusicianLevel, instrument: Option<Instrument>) -> StudentProfile {
    StudentProfile::Musician(MusicianProfile { level, instrument })
}

fn msa_phase(phase: &str) -> Lesson {
    Lesson {
        phase: Some(Range::single(phase.to_owned())),
        ..Lesson::default()
    }
}

fn youth_service_method() -> Lesson {
    Lesson {
        page: Some(Range::single("35".to_owned())),
        method_books: vec![MethodBook::Laoureux1],
        ..Lesson::default()
    }
}

fn lessons_failures() -> [(StudentLessonsGatewayError, ErrorKindDto); 3] {
    let details = || REASON.to_owned();

    [
        (
            StudentLessonsGatewayError::Transient { details: details() },
            ErrorKindDto::Network,
        ),
        (
            StudentLessonsGatewayError::UnexpectedResponse { details: details() },
            ErrorKindDto::UnexpectedResponse,
        ),
        (
            StudentLessonsGatewayError::SessionExpired { details: details() },
            ErrorKindDto::SessionExpired,
        ),
    ]
}

fn report(kind: ErrorKindDto) -> ErrorReportDto {
    ErrorReportDto {
        kind,
        details: REASON.to_owned(),
    }
}

#[test]
fn lessons_and_progress_are_asked_for_the_same_student() {
    let (asked_for, asked) = mpsc::channel();
    let asked_for_progress = asked_for.clone();
    let presenter = presenter_over(FakeSam {
        lessons: Box::new(move |id| {
            asked_for
                .send(format!("lessons of {}", id.as_str()))
                .unwrap();
            Ok(StudentLessons::default())
        }),
        profile: Box::new(move |id| {
            asked_for_progress
                .send(format!("progress of {}", id.as_str()))
                .unwrap();
            Ok(StudentProfile::NotAMusician)
        }),
    });

    presenter.load(STUDENT_ID.to_owned());

    let mut asked: Vec<_> = asked.try_iter().collect();
    asked.sort();
    assert_eq!(asked, ["lessons of 500132", "progress of 500132"]);
}

#[test]
fn a_panic_in_the_lessons_is_a_failure_and_in_the_progress_makes_it_unavailable() {
    let without_lessons = presenter_over(FakeSam {
        lessons: Box::new(|_| panic!("{REASON}")),
        ..FakeSam::default()
    });
    let without_progress = presenter_over(FakeSam {
        profile: Box::new(|_| panic!("{REASON}")),
        ..FakeSam::default()
    });

    without_lessons.load(STUDENT_ID.to_owned());
    without_progress.load(STUDENT_ID.to_owned());

    assert_eq!(
        without_lessons.states().current(),
        LessonsState::Failure {
            report: report(ErrorKindDto::Unknown)
        }
    );
    assert_eq!(
        without_progress.states().current(),
        LessonsState::Loaded {
            msa: Vec::new(),
            method: Vec::new(),
            progress: ProgressDto::Unavailable {
                report: report(ErrorKindDto::Unknown)
            },
        }
    );
}

#[test]
fn a_late_answer_for_an_earlier_student_is_ignored() {
    let late_answers = [
        Ok(lessons_described_as("first")),
        Err(StudentLessonsGatewayError::Transient {
            details: REASON.to_owned(),
        }),
    ];

    for late_answer in late_answers {
        let (asked_for_first, first_asked) = mpsc::channel();
        let (answer_first, first_answers) = mpsc::channel();
        let first_answers = Mutex::new(first_answers);
        let presenter = presenter_over(FakeSam {
            lessons: Box::new(move |id| {
                if id.as_str() == "second" {
                    return Ok(lessons_described_as("second"));
                }
                asked_for_first.send(()).unwrap();
                first_answers.lock().unwrap().recv().unwrap()
            }),
            ..FakeSam::default()
        });

        thread::scope(|scope| {
            scope.spawn(|| presenter.load("first".to_owned()));
            first_asked.recv().unwrap();
            presenter.load("second".to_owned());
            answer_first.send(late_answer).unwrap();
        });

        let state = presenter.states().current();
        let LessonsState::Loaded { msa, .. } = state else {
            panic!("the second student should be shown, got {state:?}");
        };
        assert_eq!(msa.first().unwrap().description, "second");
    }
}

#[test]
fn every_clef_is_carried() {
    for (clef, expected) in [
        (Clef::G, ClefDto::G),
        (Clef::C, ClefDto::C),
        (Clef::F, ClefDto::F),
    ] {
        let (msa, _) = loaded_lessons(StudentLessons {
            msa: vec![Lesson {
                clef: Some(clef),
                ..Lesson::default()
            }],
            ..StudentLessons::default()
        });

        let clefs: Vec<_> = msa.into_iter().map(|lesson| lesson.clef).collect();
        assert_eq!(clefs, [Some(expected)]);
    }
}

#[test]
fn an_assessment_carries_every_checkpoint_and_percentage() {
    let result = assess_progress(
        Ok(violinist(MusicianLevel::Candidate)),
        Ok(StudentLessons {
            msa: vec![msa_phase("6")],
            method: vec![youth_service_method()],
        }),
    );

    assert_eq!(
        result,
        ProgressDto::Assessed {
            assessment: ProgressAssessmentDto {
                checkpoints: vec![
                    CheckpointDto {
                        level: ProgressionLevelDto::Candidate,
                        status: CheckpointStatusDto::Achieved,
                    },
                    CheckpointDto {
                        level: ProgressionLevelDto::Practice,
                        status: CheckpointStatusDto::Pending,
                    },
                    CheckpointDto {
                        level: ProgressionLevelDto::YouthService,
                        status: CheckpointStatusDto::Pending,
                    },
                    CheckpointDto {
                        level: ProgressionLevelDto::OfficialService,
                        status: CheckpointStatusDto::Pending,
                    },
                    CheckpointDto {
                        level: ProgressionLevelDto::Officialized,
                        status: CheckpointStatusDto::Pending,
                    },
                ],
                msa_relative_percent: 50.0,
                method_relative_percent: 100.0,
                next_level: Some(ProgressionLevelDto::YouthService),
            }
        }
    );
}

#[test]
fn a_checkpoint_ready_for_the_exam_is_carried_as_such() {
    let result = assess_progress(
        Ok(violinist(MusicianLevel::Candidate)),
        Ok(StudentLessons {
            msa: vec![msa_phase("12")],
            method: vec![youth_service_method()],
        }),
    );

    let ProgressDto::Assessed { assessment } = result else {
        panic!("the progress should be assessed, got {result:?}");
    };
    let ready: Vec<_> = assessment
        .checkpoints
        .into_iter()
        .filter(|checkpoint| checkpoint.status == CheckpointStatusDto::ReadyForExam)
        .map(|checkpoint| checkpoint.level)
        .collect();
    assert_eq!(ready, [ProgressionLevelDto::YouthService]);
}

#[test]
fn an_officialized_musician_has_no_next_level() {
    let result = assess_progress_of(Ok(violinist(MusicianLevel::Officialized)));

    let ProgressDto::Assessed { assessment } = result else {
        panic!("the progress should be assessed, got {result:?}");
    };
    assert_eq!(assessment.next_level, None);
}

#[test]
fn a_student_whose_progress_cannot_be_measured_is_not_a_failure() {
    for (profile, expected) in [
        (StudentProfile::NotAMusician, ProgressDto::NotAMusician),
        (
            musician_profile(MusicianLevel::Candidate, None),
            ProgressDto::NoInstrumentAssigned,
        ),
        (
            violinist(MusicianLevel::Unknown("EXÓTICO".to_owned())),
            ProgressDto::UnknownLevel {
                raw_level: "EXÓTICO".to_owned(),
            },
        ),
    ] {
        assert_eq!(assess_progress_of(Ok(profile)), expected);
    }
}

#[test]
fn a_student_sam_does_not_list_is_an_unexpected_response() {
    let result = assess_progress_of(Err(MusicianProfileGatewayError::NotFound));

    assert_eq!(
        result,
        ProgressDto::Unavailable {
            report: ErrorReportDto {
                kind: ErrorKindDto::UnexpectedResponse,
                details: "no student found with the given id".to_owned(),
            }
        }
    );
}

#[test]
fn an_instrument_without_published_requirements_is_an_unknown_failure() {
    let result = assess_progress_of(Ok(musician_profile(
        MusicianLevel::Candidate,
        Some(Instrument::AltoClarinet),
    )));

    assert_eq!(
        result,
        ProgressDto::Unavailable {
            report: ErrorReportDto {
                kind: ErrorKindDto::Unknown,
                details: "no published test requirements for AltoClarinet".to_owned(),
            }
        }
    );
}

#[test]
fn every_kind_of_profile_failure_is_reported_with_its_reason() {
    let details = || REASON.to_owned();

    for (failure, kind) in [
        (
            MusicianProfileGatewayError::Transient { details: details() },
            ErrorKindDto::Network,
        ),
        (
            MusicianProfileGatewayError::UnexpectedResponse { details: details() },
            ErrorKindDto::UnexpectedResponse,
        ),
        (
            MusicianProfileGatewayError::SessionExpired { details: details() },
            ErrorKindDto::SessionExpired,
        ),
    ] {
        assert_eq!(
            assess_progress_of(Err(failure)),
            ProgressDto::Unavailable {
                report: report(kind)
            }
        );
    }
}

#[test]
fn an_assessment_without_lessons_is_reported_with_the_reason() {
    for (failure, kind) in lessons_failures() {
        let result = assess_progress(Ok(violinist(MusicianLevel::Candidate)), Err(failure));

        assert_eq!(
            result,
            ProgressDto::Unavailable {
                report: report(kind)
            }
        );
    }
}

fn lessons_described_as(description: &str) -> StudentLessons {
    StudentLessons {
        msa: vec![Lesson {
            description: Some(description.to_owned()),
            ..Lesson::default()
        }],
        method: Vec::new(),
    }
}

fn loaded_lessons(recorded: StudentLessons) -> (Vec<LessonItemDto>, Vec<LessonItemDto>) {
    let presenter = presenter_over(FakeSam {
        lessons: Box::new(move |_| Ok(recorded.clone())),
        ..FakeSam::default()
    });

    presenter.load(STUDENT_ID.to_owned());

    let state = presenter.states().current();
    let LessonsState::Loaded { msa, method, .. } = state else {
        panic!("the lessons should be loaded, got {state:?}");
    };
    (msa, method)
}

const fn empty_lesson(kind: LessonKindDto) -> LessonItemDto {
    LessonItemDto {
        kind,
        date: None,
        phase: String::new(),
        page: String::new(),
        lesson: String::new(),
        clef: None,
        description: String::new(),
        instructor: String::new(),
        method: String::new(),
        has_notes: false,
    }
}

fn states_of(presenter: &LessonsPresenter) -> Receiver<LessonsState> {
    let (subscriber, states) = mpsc::channel();
    presenter
        .states()
        .subscribe(move |state| subscriber.send(state).is_ok());
    states
}

fn presenter_over(sam: FakeSam) -> LessonsPresenter {
    let sam = Arc::new(sam);

    LessonsPresenter::new(LessonsUseCases {
        retrieve_student_lessons: RetrieveStudentLessonsUseCase::new(sam.clone()),
        assess_student_progress: AssessStudentProgressUseCase::new(sam.clone(), sam),
    })
}

/// By default SAM has no lessons recorded and says nobody is a musician.
struct FakeSam {
    lessons: Answer<Result<StudentLessons, StudentLessonsGatewayError>>,
    profile: Answer<Result<StudentProfile, MusicianProfileGatewayError>>,
}

type Answer<T> = Box<dyn Fn(&StudentId) -> T + Send + Sync>;

impl Default for FakeSam {
    fn default() -> Self {
        Self {
            lessons: Box::new(|_| Ok(StudentLessons::default())),
            profile: Box::new(|_| Ok(StudentProfile::NotAMusician)),
        }
    }
}

impl StudentLessonsGateway for FakeSam {
    fn get_all_for_student_with_id(
        &self,
        id: &StudentId,
    ) -> Result<StudentLessons, StudentLessonsGatewayError> {
        (self.lessons)(id)
    }
}

impl MusicianProfileGateway for FakeSam {
    fn get_by_id(&self, id: &StudentId) -> Result<StudentProfile, MusicianProfileGatewayError> {
        (self.profile)(id)
    }
}

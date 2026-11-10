use std::sync::Arc;

use chrono::NaiveDate;
use pretty_assertions::assert_eq;
use student::application::gateways::{
    FailureKind, StudentGateway, StudentGatewayError, StudentLessonsGateway,
    StudentLessonsGatewayError,
};
use student::application::use_cases::{EvaluationFormError, SuggestEvaluationDefaultsUseCase};
use student::domain::entities::{
    EvaluationDefaults, Instrument, Lesson, Location, MethodBook, MusicianLevel, OrganistLevel,
    Student, StudentId, StudentLessons, StudentPosition, TestType,
};

#[test]
fn positions_with_no_next_test_on_the_form_suggest_nothing() {
    let positions = [
        musician(MusicianLevel::Officialized),
        musician(MusicianLevel::Unknown("EXOTIC".to_owned())),
        StudentPosition::Organist {
            level: OrganistLevel::Candidate,
        },
        StudentPosition::GemSecretary,
        StudentPosition::Unknown("OTHER".to_owned()),
    ];

    for position in positions {
        assert_eq!(suggestion_for(position), Ok(None));
    }
}

#[test]
fn a_student_missing_from_the_records_is_not_found() {
    let result = defaults_given(Ok(vec![]), Ok(StudentLessons::default()));

    assert_eq!(result, Err(EvaluationFormError::StudentNotFound));
}

#[test]
fn a_failure_to_retrieve_students_is_propagated() {
    let error = StudentGatewayError::UnableToPerformOperation {
        kind: FailureKind::Transient,
        details: "offline".to_owned(),
    };

    let result = defaults_given(Err(error.clone()), Ok(StudentLessons::default()));

    assert_eq!(result, Err(EvaluationFormError::Students(error)));
}

#[test]
fn a_musician_is_suggested_the_test_after_their_level() {
    let suggestions = [
        (MusicianLevel::Candidate, TestType::YouthService),
        (MusicianLevel::Practice, TestType::YouthService),
        (MusicianLevel::YouthService, TestType::OfficialService),
        (
            MusicianLevel::YouthServicePractice,
            TestType::OfficialService,
        ),
        (MusicianLevel::OfficialService, TestType::Officialization),
    ];

    for (level, test_type) in suggestions {
        assert_eq!(suggestion_for(musician(level)), Ok(Some(test_type)));
    }
}

#[test]
fn the_method_of_the_latest_lesson_is_suggested() {
    let lessons = StudentLessons {
        msa: vec![],
        method: vec![
            method_lesson((2026, 1, 10), MethodBook::Pares),
            method_lesson((2026, 9, 3), MethodBook::Galli),
            method_lesson((2026, 5, 20), MethodBook::AlmeidaDiasFlute),
        ],
    };

    assert_eq!(method_given(lessons), Some("GALLI".to_owned()));
}

#[test]
fn an_undated_lesson_never_counts_as_the_latest() {
    let lessons = StudentLessons {
        msa: vec![],
        method: vec![
            Lesson {
                date: None,
                ..method_lesson((2026, 1, 1), MethodBook::Pares)
            },
            method_lesson((2020, 1, 1), MethodBook::Galli),
        ],
    };

    assert_eq!(method_given(lessons), Some("GALLI".to_owned()));
}

#[test]
fn no_method_is_suggested_without_lessons() {
    assert_eq!(method_given(StudentLessons::default()), None);
}

#[test]
fn lessons_that_cannot_be_loaded_only_leave_the_method_blank() {
    let result = defaults_given(
        Ok(vec![student(StudentPosition::GemSecretary)]),
        Err(StudentLessonsGatewayError::UnableToPerformOperation {
            kind: FailureKind::Transient,
            details: "offline".to_owned(),
        }),
    );

    assert_eq!(result.map(|defaults| defaults.method_name), Ok(None));
}

#[test]
fn an_unrecognised_method_is_named_by_the_start_of_its_title() {
    let lessons = StudentLessons {
        msa: vec![],
        method: vec![Lesson {
            method: Some("ARBAN - METODO COMPLETO - TROMPETE".to_owned()),
            method_books: vec![],
            ..method_lesson((2026, 1, 1), MethodBook::Galli)
        }],
    };

    assert_eq!(method_given(lessons), Some("ARBAN".to_owned()));
}

#[test]
fn lessons_that_name_no_method_are_passed_over() {
    let lessons = StudentLessons {
        msa: vec![],
        method: vec![
            method_lesson((2026, 1, 1), MethodBook::Galli),
            Lesson {
                method: None,
                method_books: vec![],
                ..method_lesson((2026, 9, 1), MethodBook::Pares)
            },
        ],
    };

    assert_eq!(method_given(lessons), Some("GALLI".to_owned()));
}

#[test]
fn every_method_book_goes_by_the_name_teachers_know_it_by() {
    let names = [
        (MethodBook::Laoureux1, "LAOUREUX"),
        (MethodBook::Laoureux3, "LAOUREUX"),
        (MethodBook::Ccb, "SCHMOLL"),
        (MethodBook::HansSitt1, "HANS SITT"),
        (MethodBook::BrittenViolin1, "BRITTEN"),
        (MethodBook::BrittenViola1, "BRITTEN"),
        (MethodBook::BrittenCello1, "BRITTEN"),
        (MethodBook::BeginningStringsViola, "BEGINNING STRINGS"),
        (MethodBook::BeginningStringsCello, "BEGINNING STRINGS"),
        (MethodBook::BertaVolmer1, "BERTA VOLMER"),
        (MethodBook::ATuneADay3, "A TUNE A DAY"),
        (MethodBook::Dotzauer1, "DOTZAUER"),
        (MethodBook::Dotzauer2, "DOTZAUER"),
        (MethodBook::Pares, "PARÉS"),
        (MethodBook::Galli, "GALLI"),
        (MethodBook::AlmeidaDiasFlute, "ALMEIDA DIAS"),
        (MethodBook::AlmeidaDiasSaxophone, "ALMEIDA DIAS"),
        (MethodBook::AlmeidaDiasTrumpet, "ALMEIDA DIAS"),
        (MethodBook::AlmeidaDiasHorn, "ALMEIDA DIAS"),
        (MethodBook::AlmeidaDiasTrombone, "ALMEIDA DIAS"),
        (MethodBook::AlmeidaDiasTuba, "ALMEIDA DIAS"),
        (MethodBook::RubankOboe1, "RUBANK"),
        (MethodBook::RubankOboe2, "RUBANK"),
        (MethodBook::RubankTrumpet, "RUBANK"),
        (MethodBook::RubankElementaryHorn, "RUBANK"),
        (MethodBook::RubankIntermediateHorn, "RUBANK"),
        (MethodBook::RubankTrombone, "RUBANK"),
        (MethodBook::RubankTuba, "RUBANK"),
        (MethodBook::GiampieriOboe, "GIAMPIERI"),
        (MethodBook::GiampieriBassoon, "GIAMPIERI"),
        (MethodBook::GiampieriClarinet, "GIAMPIERI"),
        (MethodBook::GiampieriSaxophone, "GIAMPIERI"),
        (MethodBook::Weissenborn, "WEISSENBORN"),
        (MethodBook::DomingosPecci, "DOMINGOS PECCI"),
        (MethodBook::GalperClarinet1, "GALPER"),
        (MethodBook::GalperClarinet2, "GALPER"),
        (MethodBook::GalperAltoBass1, "GALPER"),
        (MethodBook::GalperAltoBass2, "GALPER"),
        (MethodBook::NaborPiresCamargo, "NABOR PIRES"),
        (MethodBook::AmadeuRussoSaxophone, "AMADEU RUSSO"),
        (MethodBook::AmadeuRussoBrass, "AMADEU RUSSO"),
        (MethodBook::Getchel2, "GETCHEL"),
    ];

    for (book, name) in names {
        assert_eq!(book.name(), name);
    }
}

fn suggestion_for(position: StudentPosition) -> Result<Option<TestType>, EvaluationFormError> {
    defaults_given(Ok(vec![student(position)]), Ok(StudentLessons::default()))
        .map(|defaults| defaults.test_type)
}

fn defaults_given(
    students: Result<Vec<Student>, StudentGatewayError>,
    lessons: Result<StudentLessons, StudentLessonsGatewayError>,
) -> Result<EvaluationDefaults, EvaluationFormError> {
    SuggestEvaluationDefaultsUseCase::new(
        Arc::new(FakeStudentGateway { result: students }),
        Arc::new(FakeStudentLessonsGateway { result: lessons }),
    )
    .execute(&StudentId::new("1".to_owned()))
}

fn student(position: StudentPosition) -> Student {
    Student {
        id: StudentId::new("1".to_owned()),
        name: "Ana".to_owned(),
        position,
        location: Location {
            description: String::new(),
            congregation: String::new(),
            municipality: String::new(),
        },
    }
}

const fn musician(level: MusicianLevel) -> StudentPosition {
    StudentPosition::Musician {
        level,
        instrument: Some(Instrument::Viola),
    }
}

struct FakeStudentLessonsGateway {
    result: Result<StudentLessons, StudentLessonsGatewayError>,
}

impl StudentLessonsGateway for FakeStudentLessonsGateway {
    fn get_all_for_student_with_id(
        &self,
        _id: &StudentId,
    ) -> Result<StudentLessons, StudentLessonsGatewayError> {
        self.result.clone()
    }
}

struct FakeStudentGateway {
    result: Result<Vec<Student>, StudentGatewayError>,
}

impl StudentGateway for FakeStudentGateway {
    fn get_available_records(&self) -> Result<Vec<Student>, StudentGatewayError> {
        self.result.clone()
    }
}

fn method_given(lessons: StudentLessons) -> Option<String> {
    defaults_given(
        Ok(vec![student(StudentPosition::GemSecretary)]),
        Ok(lessons),
    )
    .ok()?
    .method_name
}

fn method_lesson((year, month, day): (i32, u32, u32), book: MethodBook) -> Lesson {
    Lesson {
        date: NaiveDate::from_ymd_opt(year, month, day),
        method: Some("Anything".to_owned()),
        method_books: vec![book],
        ..Lesson::default()
    }
}

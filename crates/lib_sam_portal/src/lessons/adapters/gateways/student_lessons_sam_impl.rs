use std::sync::Arc;

use lib_student::{
    Clef, Lesson, MethodBook, Range, StudentId, StudentLessons, StudentLessonsGateway,
    StudentLessonsGatewayError,
};

use crate::site::adapters::diagnostics::error_chain;
use crate::site::adapters::sam_client::{SamClient, SamClientError};
use crate::site::adapters::sam_pages::{MethodLesson, MsaLesson, StudentLessonsPage};

const SAM_DATE_FORMAT: &str = "%d/%m/%Y";
const RANGE_SEPARATOR: &str = " - ";
const PHASE_WORD: &str = "fase";

pub struct StudentLessonsGatewaySamImpl {
    client: Arc<dyn SamClient>,
}

impl StudentLessonsGatewaySamImpl {
    pub fn new(client: Arc<dyn SamClient>) -> Self {
        Self { client }
    }
}

impl StudentLessonsGateway for StudentLessonsGatewaySamImpl {
    fn get_all_for_student_with_id(
        &self,
        id: &StudentId,
    ) -> Result<StudentLessons, StudentLessonsGatewayError> {
        let page: StudentLessonsPage = self.client.student_lessons(id.as_str())?;

        Ok(StudentLessons {
            msa: page.msa.into_iter().map(Lesson::from).collect(),
            method: page.method.into_iter().map(Lesson::from).collect(),
        })
    }
}

impl From<SamClientError> for StudentLessonsGatewayError {
    fn from(error: SamClientError) -> Self {
        let details: String = error_chain(&error);

        match error {
            SamClientError::RequestError { .. } => Self::Transient { details },
            SamClientError::UnexpectedResponse { .. } => Self::UnexpectedResponse { details },
            SamClientError::SessionExpired => Self::SessionExpired { details },
        }
    }
}

impl From<MsaLesson> for Lesson {
    fn from(lesson: MsaLesson) -> Self {
        Self {
            id: lesson.id,
            date: lesson.date.as_deref().and_then(parse_date),
            phase: lesson.phases.as_deref().and_then(parse_range),
            page: lesson.pages.as_deref().and_then(parse_range),
            lesson: lesson.lessons.as_deref().and_then(parse_range),
            clef: lesson.clefs.as_deref().and_then(parse_clef),
            description: lesson.description,
            instructor: lesson.authorizer,
            method: None,
            method_books: Vec::new(),
        }
    }
}

impl From<MethodLesson> for Lesson {
    fn from(lesson: MethodLesson) -> Self {
        Self {
            id: lesson.id,
            date: lesson.date.as_deref().and_then(parse_date),
            phase: lesson
                .observations
                .as_deref()
                .and_then(parse_phase_from_notes),
            page: lesson.pages.as_deref().and_then(parse_range),
            lesson: lesson.lesson.as_deref().and_then(parse_range),
            clef: None,
            description: lesson.observations,
            instructor: lesson.authorizer,
            method_books: lesson
                .method
                .as_deref()
                .map_or_default(recognize_method_books),
            method: lesson.method,
        }
    }
}

fn parse_date(raw: &str) -> Option<chrono::NaiveDate> {
    chrono::NaiveDate::parse_from_str(raw, SAM_DATE_FORMAT).ok()
}

fn parse_range(raw: &str) -> Option<Range> {
    let trimmed: &str = raw.trim();

    if let Some((from, to)) = trimmed.split_once(RANGE_SEPARATOR) {
        return Some(Range::new(from.trim().to_owned(), to.trim().to_owned()));
    }

    parse_listed_range(trimmed)
}

fn parse_listed_range(listed: &str) -> Option<Range> {
    let mut values = listed
        .split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let first: &str = values.next()?;

    Some(values.next_back().map_or_else(
        || Range::single(first.to_owned()),
        |last| Range::new(first.to_owned(), last.to_owned()),
    ))
}

fn parse_phase_from_notes(notes: &str) -> Option<Range> {
    let notes: &str = notes.trim_start();
    let after_word: &str = notes
        .get(..PHASE_WORD.len())
        .filter(|word| word.eq_ignore_ascii_case(PHASE_WORD))
        .and_then(|_| notes.get(PHASE_WORD.len()..))?;
    let phase: String = after_word
        .trim_start()
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();

    (!phase.is_empty()).then(|| Range::single(phase))
}

fn parse_clef(raw: &str) -> Option<Clef> {
    match raw.trim() {
        "Sol" => Some(Clef::G),
        "Dó" | "Do" => Some(Clef::C),
        "Fá" | "Fa" => Some(Clef::F),
        _ => None,
    }
}

fn recognize_method_books(sam_name: &str) -> Vec<MethodBook> {
    let normalized: String = sam_name.split_whitespace().collect::<Vec<&str>>().join(" ");

    match normalized.as_str() {
        "NICOLAS LAOUREUX VOL. I - VIOLINO" => vec![MethodBook::Laoureux1],
        "NICOLAS LAOUREUX VOL. III - VIOLINO" => vec![MethodBook::Laoureux3],
        "MÉTODO CCB - SCHIMOLL - VIOLINO" | "2° SCHMOLL" | "SCHMOLL" => vec![MethodBook::Ccb],
        "HANS SITT - VIOLINO" => vec![MethodBook::HansSitt1],
        "ED. BRITTEN - MÉTODO FACILITADO - VIOLINO - VOLUME 1" => vec![MethodBook::BrittenViolin1],
        "BEGINNING STRINGS - VIOLA" => vec![MethodBook::BeginningStringsViola],
        "A TUNE A DAY - VIOLA" => vec![MethodBook::ATuneADay3],
        "ED. BRITTEN - MÉTODO FACILITADO - VIOLA - VOLUME 1" => vec![MethodBook::BrittenViola1],
        "BEGINNING STRINGS - VIOLONCELLO" => vec![MethodBook::BeginningStringsCello],
        "DOTZAUER - VIOLONCELLO - VOLUME 1" => vec![MethodBook::Dotzauer1],
        "DOTZAUER" => vec![MethodBook::Dotzauer1, MethodBook::Dotzauer2],
        "ED. BRITTEN - MÉTODO FACILITADO - VIOLONCELO - VOLUME 1" => {
            vec![MethodBook::BrittenCello1]
        }
        "PARÉS - FLAUTA" => vec![MethodBook::Pares],
        "GALLI - FLAUTA" => vec![MethodBook::Galli],
        "ALMEIDA DIAS - MÉTODO FACILITADO - FLAUTA" => vec![MethodBook::AlmeidaDiasFlute],
        "GIAMPIERI - OBOÉ , OBOÉ D'AMORE , CORNE INGLES" => vec![MethodBook::GiampieriOboe],
        "GIAMPIERI - FAGOTE" => vec![MethodBook::GiampieriBassoon],
        "WEISSENBORN - FAGOTE" => vec![MethodBook::Weissenborn],
        "GIAMPIERI - CLARINETE SIB / LA" => vec![MethodBook::GiampieriClarinet],
        "GALPER - CLARINETE SIB / LA" => {
            vec![MethodBook::GalperClarinet1, MethodBook::GalperClarinet2]
        }
        "NABOR PIRES CAMARGO - CLARINETE SIB / LA" => vec![MethodBook::NaborPiresCamargo],
        "GALPER - CLARINETE ALTO MIB / CLARINETE BAIXO SIB" => {
            vec![MethodBook::GalperAltoBass1, MethodBook::GalperAltoBass2]
        }
        "AMADEU RUSSO - PADRONIZAÇÃO DE ENSINO - SAXOFONES SOPRANO, ALTO, TENOR, BARÍTONO" => {
            vec![MethodBook::AmadeuRussoSaxophone]
        }
        "ALMEIDA DIAS - MÉTODO PRÁTICO - SAXOFONES SOPRANO, ALTO, TENOR, BARÍTONO" => {
            vec![MethodBook::AlmeidaDiasSaxophone]
        }
        "RUBANK - TROMPETE, CORNET, FLUGELHORN" => vec![MethodBook::RubankTrumpet],
        "AMADEU RUSSO - TROMPETE, CORNET, FLUGELHORN, TROMBONE, EUPHONIO, BARÍTONO DE PISTO" => {
            vec![MethodBook::AmadeuRussoBrass]
        }
        "ALMEIDA DIAS - MÉTODO PRÁTICO - TROMPETE, CORNET, FLUGELHORN" => {
            vec![MethodBook::AlmeidaDiasTrumpet]
        }
        "RUBANK ELEMENTARY- TROMPA FA / SIB" => vec![MethodBook::RubankElementaryHorn],
        "ALMEIDA DIAS - MÉTODO PRÁTICO - TROMPA FA / SIB" => vec![MethodBook::AlmeidaDiasHorn],
        "RUBANK - TROMBONE, TROMBONITO, BARÍTONO, EUPHONIUM" => vec![MethodBook::RubankTrombone],
        "ALMEIDA DIAS - MÉTODO PRÁTICO - TROMBONE, TROMBONITO, BARÍTONO, EUPHONIUM" => {
            vec![MethodBook::AlmeidaDiasTrombone]
        }
        "ALMEIDA DIAS - MÉTODO PRÁTICO - TUBA" => vec![MethodBook::AlmeidaDiasTuba],
        _ => Vec::new(),
    }
}

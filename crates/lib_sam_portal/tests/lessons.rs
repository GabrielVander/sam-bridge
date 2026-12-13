#![allow(clippy::unwrap_used, clippy::panic)]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use chrono::NaiveDate;
use lib_sam_portal::{CachePolicy, CacheTtl, SamEndpoints, SamPortal, SamSite, SystemClock};
use lib_student::{
    Clef, Lesson, MethodBook, Range, StudentId, StudentLessons, StudentLessonsGatewayError,
};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const UNREACHABLE_SITE: &str = "http://127.0.0.1:1";

#[test]
fn a_lessons_page_is_read_into_both_kinds_of_lesson() {
    assert_eq!(
        lessons_served(&student_lessons_page()),
        StudentLessons {
            msa: vec![Lesson {
                id: Some("559783".to_owned()),
                date: NaiveDate::from_ymd_opt(2025, 9, 9),
                phase: Some(Range::single("4.5".to_owned())),
                page: Some(Range::single("38".to_owned())),
                lesson: Some(Range::new("7".to_owned(), "8".to_owned())),
                clef: Some(Clef::G),
                description: Some("Passou lições 7 e 8, estudar próximas lições.".to_owned()),
                instructor: Some("BELTRANO DA SILVA".to_owned()),
                method: None,
                method_books: Vec::new(),
            }],
            method: vec![Lesson {
                id: Some("214020".to_owned()),
                date: NaiveDate::from_ymd_opt(2023, 12, 4),
                phase: None,
                page: Some(Range::single("00".to_owned())),
                lesson: Some(Range::single("00".to_owned())),
                clef: None,
                description: Some("Postura do violino".to_owned()),
                instructor: Some("FULANO DE TAL".to_owned()),
                method: Some("MÉTODO CCB - SCHIMOLL - VIOLINO".to_owned()),
                method_books: vec![MethodBook::Ccb],
            }],
        }
    );
}

#[test]
fn both_kinds_of_lesson_come_from_one_fetch_without_a_dashboard_visit() {
    let sam = sam_answering(html_response(&student_lessons_page()));

    let _ = lessons_at(&sam.uri());

    let requests = smol::block_on(sam.received_requests()).unwrap();
    let paths: Vec<_> = requests.iter().map(|request| request.url.path()).collect();
    assert_eq!(paths, ["/licoes/index/500132"]);
}

#[test]
fn an_unexpected_status_is_named_in_the_failure() {
    let result = lessons_answered_with(ResponseTemplate::new(500));

    let Err(StudentLessonsGatewayError::UnexpectedResponse { details }) = result else {
        panic!("the status should be unexpected, got: {result:?}");
    };
    assert!(details.contains("500"), "got: {details}");
}

#[test]
fn a_redirect_away_from_the_lessons_page_means_the_session_expired() {
    let result = lessons_answered_with(ResponseTemplate::new(307));

    assert!(
        matches!(
            result,
            Err(StudentLessonsGatewayError::SessionExpired { .. })
        ),
        "got: {result:?}"
    );
}

#[test]
fn an_unreachable_site_fails_naming_the_page_it_could_not_open() {
    let result = lessons_at(UNREACHABLE_SITE);

    let Err(StudentLessonsGatewayError::Transient { details }) = result else {
        panic!("a network failure should be transient, got: {result:?}");
    };
    assert!(details.contains("student_lessons"), "got: {details}");
}

#[test]
fn a_page_cut_short_is_a_transient_failure() {
    let result = lessons_at(&site_hanging_up_halfway_through_its_answer());

    assert!(
        matches!(result, Err(StudentLessonsGatewayError::Transient { .. })),
        "got: {result:?}"
    );
}

#[test]
fn a_page_without_lesson_tables_has_no_lessons() {
    for body in [
        "",
        "   ",
        "<html><body></body></html>",
        "<html><body><h1>Informação não encontrada</h1></body></html>",
        r#"<html><body><div id="msa">Nenhum registro encontrado</div></body></html>"#,
        r#"<html><body><div id="msa"><table id="datatable1"><thead><tr><th>Data da Lição</th></tr></thead></table></div><table id="datatable3"><thead><tr><th>Páginas</th></tr></thead></table></body></html>"#,
    ] {
        assert_eq!(
            lessons_served(body),
            StudentLessons::default(),
            "page {body:?}"
        );
    }
}

#[test]
fn a_page_without_the_method_table_still_lists_the_msa_lessons() {
    let lessons = lessons_served(&lessons_page(
        &msa_table(r#"<tr id="msa_1"><td>01/01/2024</td></tr>"#),
        "<!-- no datatable3 on this page -->",
    ));

    assert_eq!(
        lessons,
        StudentLessons {
            msa: vec![Lesson {
                id: Some("1".to_owned()),
                date: NaiveDate::from_ymd_opt(2024, 1, 1),
                ..Lesson::default()
            }],
            method: Vec::new(),
        }
    );
}

#[test]
fn every_msa_row_is_read_with_all_its_fields() {
    let lessons = msa_lessons_listed(
        r#"<tr id="msa_538784" role="row" class="odd">
            <td>19/08/2025</td>
            <td>3.4 - 4.1</td>
            <td>30 - 34</td>
            <td></td>
            <td></td>
            <td>Revisão: Ligaduras. Estudar exercícios 1 e 2, página 32. </td>
            <td>CICLANO SOUZA</td>
            <td><button onclick="delete_lancamento_msa(538784)">Apagar</button></td>
        </tr><tr id="msa_559783" role="row" class="even">
            <td>09/09/2025</td>
            <td>4.5 - 4.5</td>
            <td>38 - 38</td>
            <td>7 - 8</td>
            <td>Sol</td>
            <td>Passou lições 7 e 8, estudar próximas lições.</td>
            <td>BELTRANO DA SILVA</td>
            <td><button onclick="delete_lancamento_msa(559783)">Apagar</button></td>
        </tr>"#,
    );

    assert_eq!(
        lessons,
        vec![
            Lesson {
                id: Some("538784".to_owned()),
                date: NaiveDate::from_ymd_opt(2025, 8, 19),
                phase: Some(Range::new("3.4".to_owned(), "4.1".to_owned())),
                page: Some(Range::new("30".to_owned(), "34".to_owned())),
                description: Some(
                    "Revisão: Ligaduras. Estudar exercícios 1 e 2, página 32.".to_owned()
                ),
                instructor: Some("CICLANO SOUZA".to_owned()),
                ..Lesson::default()
            },
            Lesson {
                id: Some("559783".to_owned()),
                date: NaiveDate::from_ymd_opt(2025, 9, 9),
                phase: Some(Range::new("4.5".to_owned(), "4.5".to_owned())),
                page: Some(Range::new("38".to_owned(), "38".to_owned())),
                lesson: Some(Range::new("7".to_owned(), "8".to_owned())),
                clef: Some(Clef::G),
                description: Some("Passou lições 7 e 8, estudar próximas lições.".to_owned()),
                instructor: Some("BELTRANO DA SILVA".to_owned()),
                method: None,
                method_books: Vec::new(),
            },
        ]
    );
}

#[test]
fn an_msa_row_without_any_field_is_still_read() {
    let lessons = msa_lessons_listed(
        r#"<tr><td></td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr><tr id="msa_1"></tr>"#,
    );

    assert_eq!(
        lessons,
        vec![
            Lesson::default(),
            Lesson {
                id: Some("1".to_owned()),
                ..Lesson::default()
            }
        ],
        "rows without an authorizer or any other field must not be dropped"
    );
}

#[test]
fn a_cell_with_inline_markup_is_read_as_its_text() {
    let lessons = msa_lessons_listed(
        "<tr><td></td><td></td><td></td><td></td><td></td><td>  Revisão: <b>Ligaduras</b>. Estudar.  </td><td></td></tr>",
    );

    assert_eq!(
        lessons,
        vec![Lesson {
            description: Some("Revisão:  Ligaduras . Estudar.".to_owned()),
            ..Lesson::default()
        }]
    );
}

#[test]
fn an_empty_msa_table_has_no_lessons() {
    assert_eq!(msa_lessons_listed(""), Vec::new());
}

#[test]
fn every_method_row_is_read_with_all_its_fields() {
    let lessons = method_lessons_listed(
        r#"<tr id="mtd_738654" role="row" class="odd">
            <td>00</td>
            <td>00</td>
            <td>MÉTODO CCB - SCHIMOLL - VIOLINO</td>
            <td>24/03/2026</td>
            <td>FULANO DE TAL</td>
            <td>30/03/2026 18:38:29</td>
            <td>Revisão para RJM </td>
            <td><button onclick="delete_lancamento_mtd(738654)">Apagar</button></td>
        </tr><tr id="mtd_190204" role="row" class="even">
            <td>11</td>
            <td>7</td>
            <td>MÉTODO CCB - SCHIMOLL - VIOLINO</td>
            <td>23/10/2023</td>
            <td>FULANO DE TAL</td>
            <td>23/10/2023 20:35:24</td>
            <td></td>
            <td><button onclick="delete_lancamento_mtd(190204)">Apagar</button></td>
        </tr>"#,
    );

    assert_eq!(
        lessons,
        vec![
            Lesson {
                id: Some("738654".to_owned()),
                date: NaiveDate::from_ymd_opt(2026, 3, 24),
                page: Some(Range::single("00".to_owned())),
                lesson: Some(Range::single("00".to_owned())),
                description: Some("Revisão para RJM".to_owned()),
                instructor: Some("FULANO DE TAL".to_owned()),
                method: Some("MÉTODO CCB - SCHIMOLL - VIOLINO".to_owned()),
                method_books: vec![MethodBook::Ccb],
                ..Lesson::default()
            },
            Lesson {
                id: Some("190204".to_owned()),
                date: NaiveDate::from_ymd_opt(2023, 10, 23),
                page: Some(Range::single("11".to_owned())),
                lesson: Some(Range::single("7".to_owned())),
                instructor: Some("FULANO DE TAL".to_owned()),
                method: Some("MÉTODO CCB - SCHIMOLL - VIOLINO".to_owned()),
                method_books: vec![MethodBook::Ccb],
                ..Lesson::default()
            },
        ]
    );
}

#[test]
fn every_string_method_book_the_requirements_name_is_recognized() {
    assert_recognized(&[
        (
            "NICOLAS LAOUREUX VOL. I - VIOLINO",
            &[MethodBook::Laoureux1],
        ),
        (
            "NICOLAS LAOUREUX  VOL. III - VIOLINO",
            &[MethodBook::Laoureux3],
        ),
        ("MÉTODO CCB - SCHIMOLL - VIOLINO", &[MethodBook::Ccb]),
        ("2° SCHMOLL", &[MethodBook::Ccb]),
        ("SCHMOLL", &[MethodBook::Ccb]),
        ("HANS SITT - VIOLINO", &[MethodBook::HansSitt1]),
        (
            "ED. BRITTEN - MÉTODO FACILITADO - VIOLINO - VOLUME 1",
            &[MethodBook::BrittenViolin1],
        ),
        (
            "BEGINNING STRINGS - VIOLA",
            &[MethodBook::BeginningStringsViola],
        ),
        ("A TUNE A DAY - VIOLA", &[MethodBook::ATuneADay3]),
        (
            "ED. BRITTEN - MÉTODO FACILITADO - VIOLA - VOLUME 1",
            &[MethodBook::BrittenViola1],
        ),
        (
            "BEGINNING STRINGS - VIOLONCELLO",
            &[MethodBook::BeginningStringsCello],
        ),
        (
            "DOTZAUER - VIOLONCELLO - VOLUME 1",
            &[MethodBook::Dotzauer1],
        ),
        ("DOTZAUER", &[MethodBook::Dotzauer1, MethodBook::Dotzauer2]),
        (
            "ED. BRITTEN - MÉTODO FACILITADO - VIOLONCELO - VOLUME 1",
            &[MethodBook::BrittenCello1],
        ),
    ]);
}

#[test]
fn every_woodwind_method_book_the_requirements_name_is_recognized() {
    assert_recognized(&[
        ("PARÉS - FLAUTA", &[MethodBook::Pares]),
        ("GALLI - FLAUTA", &[MethodBook::Galli]),
        (
            "ALMEIDA DIAS - MÉTODO FACILITADO - FLAUTA",
            &[MethodBook::AlmeidaDiasFlute],
        ),
        (
            "GIAMPIERI - OBOÉ , OBOÉ D'AMORE , CORNE INGLES",
            &[MethodBook::GiampieriOboe],
        ),
        ("GIAMPIERI - FAGOTE", &[MethodBook::GiampieriBassoon]),
        ("WEISSENBORN - FAGOTE", &[MethodBook::Weissenborn]),
        (
            "GIAMPIERI - CLARINETE SIB / LA",
            &[MethodBook::GiampieriClarinet],
        ),
        (
            "GALPER  - CLARINETE SIB / LA",
            &[MethodBook::GalperClarinet1, MethodBook::GalperClarinet2],
        ),
        (
            "NABOR PIRES CAMARGO - CLARINETE SIB / LA",
            &[MethodBook::NaborPiresCamargo],
        ),
        (
            "GALPER - CLARINETE ALTO MIB / CLARINETE BAIXO SIB",
            &[MethodBook::GalperAltoBass1, MethodBook::GalperAltoBass2],
        ),
        (
            "AMADEU RUSSO - PADRONIZAÇÃO DE ENSINO - SAXOFONES SOPRANO, ALTO, TENOR, BARÍTONO",
            &[MethodBook::AmadeuRussoSaxophone],
        ),
        (
            "ALMEIDA DIAS - MÉTODO PRÁTICO - SAXOFONES SOPRANO, ALTO, TENOR, BARÍTONO",
            &[MethodBook::AlmeidaDiasSaxophone],
        ),
    ]);
}

#[test]
fn every_brass_method_book_the_requirements_name_is_recognized() {
    assert_recognized(&[
        (
            "RUBANK - TROMPETE, CORNET, FLUGELHORN",
            &[MethodBook::RubankTrumpet],
        ),
        (
            "AMADEU RUSSO - TROMPETE, CORNET, FLUGELHORN, TROMBONE, EUPHONIO, BARÍTONO DE PISTO",
            &[MethodBook::AmadeuRussoBrass],
        ),
        (
            "ALMEIDA DIAS - MÉTODO PRÁTICO - TROMPETE, CORNET, FLUGELHORN",
            &[MethodBook::AlmeidaDiasTrumpet],
        ),
        (
            "RUBANK ELEMENTARY- TROMPA FA / SIB",
            &[MethodBook::RubankElementaryHorn],
        ),
        (
            "ALMEIDA DIAS - MÉTODO PRÁTICO - TROMPA FA / SIB",
            &[MethodBook::AlmeidaDiasHorn],
        ),
        (
            "RUBANK - TROMBONE, TROMBONITO, BARÍTONO, EUPHONIUM",
            &[MethodBook::RubankTrombone],
        ),
        (
            "ALMEIDA DIAS - MÉTODO PRÁTICO - TROMBONE, TROMBONITO, BARÍTONO, EUPHONIUM",
            &[MethodBook::AlmeidaDiasTrombone],
        ),
        (
            "ALMEIDA DIAS - MÉTODO PRÁTICO - TUBA",
            &[MethodBook::AlmeidaDiasTuba],
        ),
    ]);
}

#[test]
fn a_method_book_the_requirements_do_not_name_belongs_to_no_book() {
    for sam_name in [
        "POZZOLI",
        "OUTROS (DIGITAR O NOME DO MÉTODO NO CAMPO OBSERVAÇÕES)",
    ] {
        assert_eq!(method_books_of(sam_name), Vec::new(), "method {sam_name:?}");
    }
}

#[test]
fn a_method_lesson_whose_notes_open_with_a_phase_records_that_phase() {
    for (notes, phase) in [
        ("Fase 25: lição 40 da pag 28 e lição 15 da pag 40", "25"),
        ("FASE 7 - lição 3", "7"),
        ("  fase 12", "12"),
    ] {
        assert_eq!(
            method_lesson_with_notes(notes).phase,
            Some(Range::single(phase.to_owned())),
            "{notes:?}"
        );
    }
}

#[test]
fn a_method_lesson_whose_notes_do_not_open_with_a_phase_records_none() {
    for notes in [
        "Estudar fase 2 das lições das lições 17,18,19,20.",
        "Fase: revisão",
        "Fases anteriores revisadas",
        "",
    ] {
        assert_eq!(method_lesson_with_notes(notes).phase, None, "{notes:?}");
    }
}

#[test]
fn a_method_row_without_any_field_is_still_read() {
    assert_eq!(
        method_lessons_listed(
            "<tr><td></td><td></td><td></td><td></td><td></td><td></td><td></td><td></td></tr>"
        ),
        vec![Lesson::default()]
    );
}

#[test]
fn an_empty_method_table_has_no_lessons() {
    assert_eq!(method_lessons_listed(""), Vec::new());
}

#[test]
fn a_date_is_read_day_first() {
    let lesson = msa_lesson_with_date("04/12/2023");

    assert_eq!(lesson.date, NaiveDate::from_ymd_opt(2023, 12, 4));
}

#[test]
fn an_unreadable_date_is_left_out() {
    let lesson = msa_lesson_with_date("not-a-date");

    assert_eq!(lesson.date, None);
}

#[test]
fn a_range_is_read_from_its_two_ends() {
    let lesson = msa_lesson_with_phases("7 - 8");

    assert_eq!(
        lesson.phase,
        Some(Range::new("7".to_owned(), "8".to_owned()))
    );
}

#[test]
fn a_single_value_is_a_range_that_starts_and_ends_there() {
    let lesson = msa_lesson_with_phases("00");

    assert_eq!(
        lesson.phase,
        Some(Range::new("00".to_owned(), "00".to_owned()))
    );
}

#[test]
fn a_listed_range_spans_its_first_to_its_last_value() {
    for (listed, from, to) in [
        ("12,13", "12", "13"),
        ("01,2,3,4,5", "01", "5"),
        ("8,9,10,11,", "8", "11"),
    ] {
        assert_eq!(
            msa_lesson_with_phases(listed).phase,
            Some(Range::new(from.to_owned(), to.to_owned())),
            "{listed:?}"
        );
    }
}

#[test]
fn a_blank_range_is_left_out() {
    for blank in ["", "   "] {
        assert_eq!(msa_lesson_with_phases(blank).phase, None);
    }
}

#[test]
fn every_clef_sam_writes_is_recognized() {
    for (raw, clef) in [
        ("Sol", Clef::G),
        ("Dó", Clef::C),
        ("Do", Clef::C),
        ("Fá", Clef::F),
        ("Fa", Clef::F),
    ] {
        assert_eq!(msa_lesson_with_clef(raw).clef, Some(clef), "clef {raw:?}");
    }
}

#[test]
fn an_unknown_clef_is_left_out() {
    assert_eq!(msa_lesson_with_clef("Xyz").clef, None);
}

fn student_lessons_page() -> String {
    r#"<html><body>
<div id="msa"><table id="datatable1"><tbody>
<tr id="msa_559783" role="row" class="even">
    <td>09/09/2025</td>
    <td>4.5 - 4.5</td>
    <td>38 - 38</td>
    <td>7 - 8</td>
    <td>Sol</td>
    <td>Passou lições 7 e 8, estudar próximas lições.</td>
    <td>BELTRANO DA SILVA</td>
</tr>
</tbody></table></div>
<table id="datatable3"><tbody>
<tr id="mtd_214020" role="row" class="even">
    <td>00</td>
    <td>00</td>
    <td>MÉTODO CCB - SCHIMOLL - VIOLINO</td>
    <td>04/12/2023</td>
    <td>FULANO DE TAL</td>
    <td>04/12/2023 21:17:17</td>
    <td>Postura do violino </td>
</tr>
</tbody></table>
</body></html>"#
        .to_string()
}

fn lessons_served(body: &str) -> StudentLessons {
    lessons_answered_with(html_response(body)).unwrap()
}

fn lessons_answered_with(
    response: ResponseTemplate,
) -> Result<StudentLessons, StudentLessonsGatewayError> {
    lessons_at(&sam_answering(response).uri())
}

fn sam_answering(lessons_page: ResponseTemplate) -> MockServer {
    smol::block_on(async {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/licoes/index/500132"))
            .respond_with(lessons_page)
            .mount(&server)
            .await;

        server
    })
}

fn site_hanging_up_halfway_through_its_answer() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();

    thread::spawn(move || {
        let (mut connection, _) = listener.accept().unwrap();
        let _ = connection.read(&mut [0; 1024]);
        let _ = connection.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 1000\r\n\r\nShort");
    });

    format!("http://{address}")
}

fn lessons_at(base_url: &str) -> Result<StudentLessons, StudentLessonsGatewayError> {
    portal_at(base_url)
        .student_lessons_gateway()
        .get_all_for_student_with_id(&StudentId::new("500132".to_owned()))
}

fn portal_at(base_url: &str) -> SamPortal {
    let site = SamSite {
        base_url: base_url.to_owned(),
        endpoints: SamEndpoints::portal(),
    };
    let http_client = reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap();
    let uncached = CachePolicy {
        ttl: CacheTtl {
            students: Duration::ZERO,
            lessons: Duration::ZERO,
        },
        clock: Arc::new(SystemClock),
    };

    SamPortal::new(&site, http_client, uncached)
}

fn html_response(body: &str) -> ResponseTemplate {
    ResponseTemplate::new(200)
        .set_body_string(body)
        .insert_header("Content-Type", "text/html")
}

fn lessons_page(msa_table_html: &str, method_table_html: &str) -> String {
    format!("<html><body>{msa_table_html}{method_table_html}</body></html>")
}

fn msa_table(rows_html: &str) -> String {
    format!(
        r#"<div id="msa"><table id="datatable1" class="table table-striped dataTable no-footer" role="grid">
    <thead><tr><th>Data da Lição</th><th>Fases</th><th>Paginas</th><th>Lições</th><th>Claves</th><th>Observações</th><th>Autorizante</th><th>Ações</th></tr></thead>
    <tbody>{rows_html}</tbody>
</table></div>"#
    )
}

fn msa_lessons_listed(rows_html: &str) -> Vec<Lesson> {
    lessons_served(&lessons_page(&msa_table(rows_html), "")).msa
}

fn method_lessons_listed(rows_html: &str) -> Vec<Lesson> {
    lessons_served(&lessons_page("", &method_table(rows_html))).method
}

fn method_table(rows_html: &str) -> String {
    format!(
        r#"<table id="datatable3" class="table table-striped table-bordered table-hover dataTable no-footer" role="grid">
    <thead><tr><th>Páginas</th><th>Lição</th><th>Método</th><th>Data da Lição</th><th>Autorizante</th><th>Data de Cadastro</th><th>Observações</th><th>Ações</th></tr></thead>
    <tbody>{rows_html}</tbody>
</table>"#
    )
}

fn assert_recognized(cases: &[(&str, &[MethodBook])]) {
    for (sam_name, books) in cases {
        assert_eq!(
            method_books_of(sam_name),
            books.to_vec(),
            "method {sam_name:?}"
        );
    }
}

fn method_books_of(sam_name: &str) -> Vec<MethodBook> {
    let row = format!(
        "<tr><td>1</td><td>1</td><td>{sam_name}</td><td></td><td></td><td></td><td></td><td></td></tr>"
    );

    method_lessons_listed(&row).pop().unwrap().method_books
}

fn method_lesson_with_notes(notes: &str) -> Lesson {
    let row = format!(
        "<tr><td>1</td><td>1</td><td>METODO</td><td></td><td></td><td></td><td>{notes}</td><td></td></tr>"
    );

    method_lessons_listed(&row).pop().unwrap()
}

fn msa_lesson_with_date(date: &str) -> Lesson {
    msa_lesson_listed_as(date, "", "")
}

fn msa_lesson_with_phases(phases: &str) -> Lesson {
    msa_lesson_listed_as("", phases, "")
}

fn msa_lesson_with_clef(clefs: &str) -> Lesson {
    msa_lesson_listed_as("", "", clefs)
}

fn msa_lesson_listed_as(date: &str, phases: &str, clefs: &str) -> Lesson {
    let row = format!(
        "<tr><td>{date}</td><td>{phases}</td><td></td><td></td><td>{clefs}</td><td></td><td></td><td></td></tr>"
    );

    msa_lessons_listed(&row).pop().unwrap()
}

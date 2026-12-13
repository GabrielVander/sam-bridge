#![allow(clippy::unwrap_used, clippy::panic)]

use std::sync::Arc;
use std::time::Duration;

use lib_sam_portal::{CachePolicy, CacheTtl, SamEndpoints, SamPortal, SamSite, SystemClock};
use lib_student::{
    Instrument, MusicianLevel, MusicianProfile, MusicianProfileGatewayError, OrganistLevel,
    Student, StudentGatewayError, StudentId, StudentPosition, StudentProfile,
};
use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const UNREACHABLE_SITE: &str = "http://127.0.0.1:1";
const STUDENT_ID: &str = "99998";

#[test]
fn a_listed_student_is_read_with_their_position_and_location() {
    let result = students_listed(
        r#"{"draw":"1","recordsTotal":1,"recordsFiltered":1,"data":[["99998","PEDRO ÁLVARES CABRAL","JARDIM PALMARES DO NORTE <span class='m-r-10'></span> | <span class='m-r-10'></span> BR-SP-ARARAQUARA-SÃO CARLOS","MÚSICO","VIOLINO","CANDIDATO(A)","99998","0"]]}"#,
    );

    assert_eq!(
        result,
        Ok(vec![Student {
            id: StudentId::new("99998".to_owned()),
            name: "PEDRO ÁLVARES CABRAL".to_owned(),
            position: musician(MusicianLevel::Candidate, Some(Instrument::Violin)),
            location: "JARDIM PALMARES DO NORTE | BR-SP-ARARAQUARA-SÃO CARLOS".to_owned(),
        }])
    );
}

#[test]
fn an_empty_listing_has_no_students() {
    assert_eq!(students_listed(r#"{"data":[]}"#), Ok(vec![]));
}

#[test]
fn unknown_fields_and_extra_columns_are_ignored() {
    assert_eq!(
        students_listed(
            r#"{"other":"field","data":[["1","N","L","R","I","LV","EXTRA-1","EXTRA-2"]]}"#
        ),
        Ok(vec![Student {
            id: StudentId::new("1".to_owned()),
            name: "N".to_owned(),
            position: StudentPosition::Unknown("R".to_owned()),
            location: "L".to_owned(),
        }])
    );
}

#[test]
fn missing_trailing_columns_are_read_as_empty() {
    assert_eq!(
        students_listed(r#"{"data":[["1","NAME"]]}"#),
        Ok(vec![Student {
            id: StudentId::new("1".to_owned()),
            name: "NAME".to_owned(),
            position: StudentPosition::Unknown(String::new()),
            location: String::new(),
        }])
    );
}

#[test]
fn every_known_musician_level_is_recognized() {
    for (listed, level) in [
        ("CANDIDATO(A)", MusicianLevel::Candidate),
        ("ENSAIO", MusicianLevel::Practice),
        ("RJM", MusicianLevel::YouthService),
        ("RJM / ENSAIO", MusicianLevel::YouthServicePractice),
        ("CULTO OFICIAL", MusicianLevel::OfficialService),
    ] {
        assert_eq!(
            position_listed_as("MÚSICO", listed, "A DEFINIR"),
            musician(level, None),
            "level {listed:?}"
        );
    }
}

#[test]
fn a_musician_level_sam_has_not_confirmed_keeps_what_sam_wrote() {
    assert_eq!(
        position_listed_as("MÚSICO", "PRÁTICO(A)", "A DEFINIR"),
        musician(MusicianLevel::Unknown("PRÁTICO(A)".to_owned()), None)
    );
}

#[test]
fn every_instrument_sam_lists_is_recognized() {
    for (listed, instrument) in [
        ("VIOLINO", Instrument::Violin),
        ("VIOLA", Instrument::Viola),
        ("VIOLONCELO", Instrument::Cello),
        ("FLAUTA", Instrument::Flute),
        ("OBOÉ", Instrument::Oboe),
        ("FAGOTE", Instrument::Bassoon),
        ("CLARINETE", Instrument::Clarinet),
        ("CLARINETE ALTO", Instrument::AltoClarinet),
        ("CLARINETE BAIXO", Instrument::BassClarinet),
        ("SAXOFONE ALTO", Instrument::AltoSaxophone),
        ("SAXOFONE SOPRANO CUR", Instrument::CurvedSopranoSaxophone),
        ("SAXOFONE SOPRANO RET", Instrument::StraightSopranoSaxophone),
        ("SAXOFONE TENOR", Instrument::TenorSaxophone),
        ("TROMPETE", Instrument::Trumpet),
        ("CORNET", Instrument::Cornet),
        ("FLUGELHORN", Instrument::Flugelhorn),
        ("TROMPA", Instrument::FrenchHorn),
        ("TROMBONE", Instrument::Trombone),
        ("EUPHONIUM", Instrument::Euphonium),
        ("TUBA", Instrument::Tuba),
        ("CORNE INGLÊS", Instrument::EnglishHorn),
        ("VIOLINO CONTRALTO", Instrument::ContraltoViolin),
    ] {
        assert_eq!(
            position_listed_as("MÚSICO", "RJM", listed),
            musician(MusicianLevel::YouthService, Some(instrument)),
            "instrument {listed:?}"
        );
    }
}

#[test]
fn an_unrecognized_instrument_keeps_what_sam_wrote() {
    assert_eq!(
        position_listed_as("MÚSICO", "ENSAIO", "BANDOLIM"),
        musician(
            MusicianLevel::Practice,
            Some(Instrument::Unknown("BANDOLIM".to_owned()))
        )
    );
}

#[test]
fn spaces_around_an_instrument_are_ignored() {
    assert_eq!(
        position_listed_as("MÚSICO", "RJM", "  OBOÉ \t"),
        musician(MusicianLevel::YouthService, Some(Instrument::Oboe))
    );
}

#[test]
fn a_musician_whose_instrument_is_blank_or_yet_to_be_defined_has_none() {
    for listed in ["A DEFINIR", " A DEFINIR ", "", "   "] {
        assert_eq!(
            position_listed_as("MÚSICO", "CANDIDATO(A)", listed),
            musician(MusicianLevel::Candidate, None),
            "instrument {listed:?}"
        );
    }
}

#[test]
fn every_known_organist_level_is_recognized() {
    for (listed, level) in [
        ("CANDIDATO(A)", OrganistLevel::Candidate),
        ("ENSAIO", OrganistLevel::Practice),
        ("RJM", OrganistLevel::YouthService),
        ("CULTO OFICIAL", OrganistLevel::OfficialService),
        ("RJM / MEIA HORA", OrganistLevel::YouthServiceHalfHour),
        ("ALGO NOVO", OrganistLevel::Unknown("ALGO NOVO".to_owned())),
    ] {
        assert_eq!(
            position_listed_as("ORGANISTA", listed, "A DEFINIR"),
            StudentPosition::Organist { level },
            "level {listed:?}"
        );
    }
}

#[test]
fn a_gem_secretary_is_recognized() {
    assert_eq!(
        position_listed_as("SECRETÁRIO DO GEM", "RJM", "A DEFINIR"),
        StudentPosition::GemSecretary
    );
}

#[test]
fn an_unknown_role_keeps_what_sam_wrote() {
    assert_eq!(
        position_listed_as("BATERISTA", "CANDIDATO(A)", "A DEFINIR"),
        StudentPosition::Unknown("BATERISTA".to_owned())
    );
}

#[test]
fn a_location_without_markup_is_read_as_it_is() {
    for location in ["SOME PLAIN LOCATION", ""] {
        let listing = json!({ "data": [[STUDENT_ID, "SOMEONE", location]] });

        let students = students_listed(&listing.to_string()).unwrap();

        assert_eq!(students.first().unwrap().location, location);
    }
}

#[test]
fn sam_only_lists_students_after_a_visit_to_the_dashboard() {
    let sam = sam_answering(ResponseTemplate::new(200), listing_of_one_musician());

    let _ = students_at(&sam.uri());

    let requests = smol::block_on(sam.received_requests()).unwrap();
    let paths: Vec<_> = requests.iter().map(|request| request.url.path()).collect();
    assert_eq!(paths, ["/painel", "/alunos/listagem"]);
}

#[test]
fn an_inaccessible_dashboard_means_the_session_expired() {
    let sam = sam_answering(ResponseTemplate::new(307), listing_of_one_musician());

    let students = students_at(&sam.uri());
    let profile = profile_at(&sam.uri(), STUDENT_ID);

    assert!(
        matches!(students, Err(StudentGatewayError::SessionExpired { .. })),
        "got: {students:?}"
    );
    assert!(
        matches!(
            profile,
            Err(MusicianProfileGatewayError::SessionExpired { .. })
        ),
        "got: {profile:?}"
    );
}

#[test]
fn an_unexpected_listing_status_is_named_in_the_failure() {
    let sam = sam_answering(ResponseTemplate::new(200), ResponseTemplate::new(500));

    let students = students_at(&sam.uri());
    let profile = profile_at(&sam.uri(), STUDENT_ID);

    let Err(StudentGatewayError::UnexpectedResponse { details }) = students else {
        panic!("the status should be unexpected, got: {students:?}");
    };
    assert!(details.contains("500"), "got: {details}");
    let Err(MusicianProfileGatewayError::UnexpectedResponse { details }) = profile else {
        panic!("the status should be unexpected, got: {profile:?}");
    };
    assert!(details.contains("500"), "got: {details}");
}

#[test]
fn an_unreachable_site_fails_naming_the_page_it_could_not_open() {
    let students = students_at(UNREACHABLE_SITE);
    let profile = profile_at(UNREACHABLE_SITE, STUDENT_ID);

    let Err(StudentGatewayError::Transient { details }) = students else {
        panic!("a network failure should be transient, got: {students:?}");
    };
    assert!(details.contains("dashboard"), "got: {details}");
    let Err(MusicianProfileGatewayError::Transient { details }) = profile else {
        panic!("a network failure should be transient, got: {profile:?}");
    };
    assert!(details.contains("dashboard"), "got: {details}");
}

#[test]
fn a_listing_that_cannot_be_read_is_an_unexpected_response() {
    for body in [
        "",
        "<html>maintenance</html>",
        "{}",
        r#"{"something": "else"}"#,
        r#"{"data": [["1", 2, "3", "4", "5", "6"]]}"#,
    ] {
        let result = students_listed(body);

        let Err(StudentGatewayError::UnexpectedResponse { details }) = result else {
            panic!("{body:?} should be unexpected, got: {result:?}");
        };
        assert!(details.contains("student listing"), "got: {details}");
    }
}

#[test]
fn a_musicians_profile_is_the_level_and_instrument_sam_lists() {
    let result = profile_listed_as("MÚSICO", "RJM", "VIOLINO");

    assert_eq!(
        result,
        Ok(StudentProfile::Musician(MusicianProfile {
            level: MusicianLevel::YouthService,
            instrument: Some(Instrument::Violin),
        }))
    );
}

#[test]
fn every_role_other_than_musician_has_no_musician_profile() {
    for role in ["ORGANISTA", "SECRETÁRIO DO GEM", "BATERISTA"] {
        assert_eq!(
            profile_listed_as(role, "RJM", "VIOLINO"),
            Ok(StudentProfile::NotAMusician),
            "role {role:?}"
        );
    }
}

#[test]
fn the_profile_of_a_student_sam_does_not_list_is_not_found() {
    let sam = sam_answering(ResponseTemplate::new(200), listing_of_one_musician());

    let result = profile_at(&sam.uri(), "does-not-exist");

    assert_eq!(result, Err(MusicianProfileGatewayError::NotFound));
}

fn position_listed_as(role: &str, level: &str, instrument: &str) -> StudentPosition {
    students_listed(&listing_of(role, level, instrument))
        .unwrap()
        .pop()
        .unwrap()
        .position
}

const fn musician(level: MusicianLevel, instrument: Option<Instrument>) -> StudentPosition {
    StudentPosition::Musician { level, instrument }
}

fn students_listed(listing: &str) -> Result<Vec<Student>, StudentGatewayError> {
    let sam = sam_answering(ResponseTemplate::new(200), json_response(listing));

    students_at(&sam.uri())
}

fn students_at(base_url: &str) -> Result<Vec<Student>, StudentGatewayError> {
    portal_at(base_url)
        .student_gateway()
        .get_available_records()
}

fn profile_listed_as(
    role: &str,
    level: &str,
    instrument: &str,
) -> Result<StudentProfile, MusicianProfileGatewayError> {
    let listing = json_response(&listing_of(role, level, instrument));
    let sam = sam_answering(ResponseTemplate::new(200), listing);

    profile_at(&sam.uri(), STUDENT_ID)
}

fn profile_at(
    base_url: &str,
    student_id: &str,
) -> Result<StudentProfile, MusicianProfileGatewayError> {
    portal_at(base_url)
        .musician_profile_gateway()
        .get_by_id(&StudentId::new(student_id.to_owned()))
}

fn sam_answering(dashboard: ResponseTemplate, listing: ResponseTemplate) -> MockServer {
    smol::block_on(async {
        let server = MockServer::start().await;
        for (page, response) in [("/painel", dashboard), ("/alunos/listagem", listing)] {
            Mock::given(method("GET"))
                .and(path(page))
                .respond_with(response)
                .mount(&server)
                .await;
        }

        server
    })
}

fn listing_of_one_musician() -> ResponseTemplate {
    json_response(&listing_of("MÚSICO", "RJM", "VIOLINO"))
}

fn listing_of(role: &str, level: &str, instrument: &str) -> String {
    json!({ "data": [[STUDENT_ID, "SOMEONE", "SOMEWHERE", role, instrument, level, STUDENT_ID, "0"]] })
        .to_string()
}

fn json_response(body: &str) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_raw(body, "application/json")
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

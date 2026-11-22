use std::sync::Arc;

use sam_portal::portal::client::{
    SamClient, SamClientError, SamCredentials, SamStudent, StudentLessonsPage,
};
use sam_portal::roster::adapters::gateways::StudentGatewaySamImpl;
use shared_kernel::failure_kind::FailureKind;
use student::musician::{Instrument, MusicianLevel, StudentId};
use student::roster::{
    Location, OrganistLevel, Student, StudentGateway, StudentGatewayError, StudentPosition,
};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[path = "support/helpers.rs"]
mod support;
use support::{FakeSamClient, UNREACHABLE_SITE, failure_of, gateway_for, sam_student};

const EMPTY_LISTING: &str = r#"{"draw":"1","recordsTotal":0,"recordsFiltered":0,"data":[]}"#;
const LOCATION: &str = "JARDIM PALMARES DO SUL <span class='m-r-10'></span> | <span class='m-r-10'></span> BR-SP-ARARAQUARA-SÃO CARLOS";

#[test]
fn a_listed_student_is_read_with_their_position_and_location() {
    let result = listing_served(
        r#"{"draw":"1","recordsTotal":1,"recordsFiltered":1,"data":[["99998","PEDRO ÁLVARES CABRAL","JARDIM PALMARES DO NORTE <span class='m-r-10'></span> | <span class='m-r-10'></span> BR-SP-ARARAQUARA-SÃO CARLOS","MÚSICO","VIOLINO","CANDIDATO(A)","99998","0"]]}"#,
    );

    assert_eq!(
        result,
        Some(Ok(vec![Student {
            id: StudentId::new("99998".to_owned()),
            name: "PEDRO ÁLVARES CABRAL".to_owned(),
            position: musician(MusicianLevel::Candidate, Some(Instrument::Violin)),
            location: Location {
                description: "JARDIM PALMARES DO NORTE | BR-SP-ARARAQUARA-SÃO CARLOS".to_owned(),
                congregation: "JARDIM PALMARES DO NORTE".to_owned(),
                municipality: "SÃO CARLOS".to_owned(),
            },
        }]))
    );
}

#[test]
fn the_dashboard_is_visited_before_the_students_listing() {
    smol::block_on(async {
        let mock_server: MockServer =
            sam_answering(ResponseTemplate::new(200), json_response(EMPTY_LISTING)).await;
        let gateway: StudentGatewaySamImpl =
            gateway_for(&mock_server.uri(), StudentGatewaySamImpl::new)
                .expect("client should be built");

        let _ = gateway.get_available_records();

        let paths: Vec<String> = mock_server
            .received_requests()
            .await
            .expect("requests should have been recorded")
            .iter()
            .map(|request| request.url.path().to_owned())
            .collect();
        assert_eq!(paths, ["/painel", "/alunos/listagem"]);
    });
}

#[test]
fn an_inaccessible_dashboard_fails_as_an_expired_session() {
    let (kind, details) =
        records_answered_with(ResponseTemplate::new(307), json_response(EMPTY_LISTING))
            .and_then(failure_of)
            .expect("students retrieval should have failed");

    assert_eq!(kind, FailureKind::SessionExpired);
    assert!(details.contains("Session expired"), "got: {details}");
}

#[test]
fn an_unexpected_listing_status_fails_naming_the_status() {
    let (kind, details) =
        records_answered_with(ResponseTemplate::new(200), ResponseTemplate::new(500))
            .and_then(failure_of)
            .expect("students retrieval should have failed");

    assert_eq!(kind, FailureKind::Unexpected);
    assert!(details.contains("500"), "got: {details}");
}

#[test]
fn a_listing_that_is_not_json_keeps_the_reason_it_could_not_be_decoded() {
    let (kind, details) = records_answered_with(
        ResponseTemplate::new(200),
        ResponseTemplate::new(200).set_body_string("<html>maintenance</html>"),
    )
    .and_then(failure_of)
    .expect("students retrieval should have failed");

    assert_eq!(kind, FailureKind::Unexpected);
    assert!(
        details.contains("Unable to decode student listing JSON response"),
        "got: {details}"
    );
    assert!(details.contains("expected value"), "got: {details}");
}

#[test]
fn a_listing_that_is_not_the_expected_json_fails_to_decode() {
    for body in [
        "",
        "{}",
        r#"{"something": "else"}"#,
        r#"{"data": [["1", 2, "3", "4", "5", "6"]]}"#,
    ] {
        let (kind, details) = listing_served(body)
            .and_then(failure_of)
            .expect("students retrieval should have failed");

        assert_eq!(kind, FailureKind::Unexpected, "body {body:?}");
        assert!(
            details.contains("Unable to decode student listing JSON response"),
            "body {body:?} got: {details}"
        );
    }
}

#[test]
fn an_empty_listing_has_no_students() {
    assert_eq!(listing_served(EMPTY_LISTING), Some(Ok(Vec::new())));
}

#[test]
fn unknown_fields_and_extra_columns_are_ignored() {
    assert_eq!(
        listing_served(
            r#"{"other":"field","data":[["1","N","L","R","I","LV","EXTRA-1","EXTRA-2"]]}"#
        ),
        Some(Ok(vec![Student {
            id: StudentId::new("1".to_owned()),
            name: "N".to_owned(),
            position: StudentPosition::Unknown("R".to_owned()),
            location: Location {
                description: "L".to_owned(),
                congregation: "L".to_owned(),
                municipality: String::new(),
            },
        }]))
    );
}

#[test]
fn missing_trailing_columns_are_read_as_empty() {
    assert_eq!(
        listing_served(r#"{"data":[["1","NAME"]]}"#),
        Some(Ok(vec![Student {
            id: StudentId::new("1".to_owned()),
            name: "NAME".to_owned(),
            position: StudentPosition::Unknown(String::new()),
            location: Location {
                description: String::new(),
                congregation: String::new(),
                municipality: String::new(),
            },
        }]))
    );
}

#[test]
fn an_unreachable_site_is_a_network_error_naming_the_operation() {
    let gateway: StudentGatewaySamImpl =
        gateway_for(UNREACHABLE_SITE, StudentGatewaySamImpl::new).expect("client should be built");

    let (kind, details) =
        failure_of(gateway.get_available_records()).expect("students retrieval should have failed");

    assert_eq!(kind, FailureKind::Transient);
    assert!(details.contains("dashboard"), "got: {details}");
}

#[test]
fn a_client_reporting_invalid_credentials_for_a_data_fetch_fails_with_an_unknown_kind() {
    let gateway: StudentGatewaySamImpl = StudentGatewaySamImpl::new(Arc::new(FailingSamClient));

    let (kind, details) =
        failure_of(gateway.get_available_records()).expect("students retrieval should have failed");

    assert_eq!(kind, FailureKind::Unclassified);
    assert!(details.contains("Invalid credentials"), "got: {details}");
}

#[test]
fn a_student_keeps_the_id_and_name_sam_lists() {
    let student: Student = student_listed_as("MÚSICO", "CANDIDATO(A)", "A DEFINIR").unwrap();

    assert_eq!(student.id.as_str(), "99999");
    assert_eq!(student.name, "CARLOS ALBERTO DE NOBREGA");
}

#[test]
fn every_known_musician_level_is_recognized() {
    for (raw, level) in [
        ("CANDIDATO(A)", MusicianLevel::Candidate),
        ("ENSAIO", MusicianLevel::Practice),
        ("RJM", MusicianLevel::YouthService),
        ("RJM / ENSAIO", MusicianLevel::YouthServicePractice),
        ("CULTO OFICIAL", MusicianLevel::OfficialService),
    ] {
        assert_eq!(
            student_listed_as("MÚSICO", raw, "A DEFINIR")
                .unwrap()
                .position,
            musician(level, None),
            "level {raw:?}"
        );
    }
}

#[test]
fn a_musician_level_sam_has_not_confirmed_keeps_what_sam_wrote() {
    assert_eq!(
        student_listed_as("MÚSICO", "PRÁTICO(A)", "A DEFINIR")
            .unwrap()
            .position,
        musician(MusicianLevel::Unknown("PRÁTICO(A)".to_owned()), None)
    );
}

#[test]
fn the_instrument_column_is_trimmed() {
    assert_eq!(
        student_listed_as("MÚSICO", "RJM", "  OBOÉ \t")
            .unwrap()
            .position,
        musician(MusicianLevel::YouthService, Some(Instrument::Oboe))
    );
}

#[test]
fn a_musician_without_an_assigned_instrument_has_no_instrument() {
    for raw in ["A DEFINIR", " A DEFINIR ", "", "   "] {
        assert_eq!(
            student_listed_as("MÚSICO", "CANDIDATO(A)", raw)
                .unwrap()
                .position,
            musician(MusicianLevel::Candidate, None),
            "instrument column {raw:?}"
        );
    }
}

#[test]
fn every_instrument_sam_lists_is_recognized() {
    for (raw, instrument) in [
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
            student_listed_as("MÚSICO", "RJM", raw).unwrap().position,
            musician(MusicianLevel::YouthService, Some(instrument)),
            "instrument {raw:?}"
        );
    }
}

#[test]
fn an_unrecognized_instrument_keeps_its_text() {
    assert_eq!(
        student_listed_as("MÚSICO", "ENSAIO", "BANDOLIM")
            .unwrap()
            .position,
        musician(
            MusicianLevel::Practice,
            Some(Instrument::Unknown("BANDOLIM".to_owned()))
        )
    );
}

#[test]
fn every_known_organist_level_is_recognized() {
    for (raw, level) in [
        ("CANDIDATO(A)", OrganistLevel::Candidate),
        ("ENSAIO", OrganistLevel::Practice),
        ("RJM", OrganistLevel::YouthService),
        ("CULTO OFICIAL", OrganistLevel::OfficialService),
        ("RJM / MEIA HORA", OrganistLevel::YouthServiceHalfHour),
        ("ALGO NOVO", OrganistLevel::Unknown("ALGO NOVO".to_owned())),
    ] {
        assert_eq!(
            student_listed_as("ORGANISTA", raw, "A DEFINIR")
                .unwrap()
                .position,
            StudentPosition::Organist { level },
            "level {raw:?}"
        );
    }
}

#[test]
fn a_gem_secretary_is_recognized() {
    assert_eq!(
        student_listed_as("SECRETÁRIO DO GEM", "RJM", "A DEFINIR")
            .unwrap()
            .position,
        StudentPosition::GemSecretary
    );
}

#[test]
fn an_unknown_role_keeps_what_sam_wrote() {
    assert_eq!(
        student_listed_as("BATERISTA", "CANDIDATO(A)", "A DEFINIR")
            .unwrap()
            .position,
        StudentPosition::Unknown("BATERISTA".to_owned())
    );
}

#[test]
fn positions_other_than_musician_ignore_the_instrument_column() {
    for (role, position) in [
        (
            "ORGANISTA",
            StudentPosition::Organist {
                level: OrganistLevel::YouthService,
            },
        ),
        ("SECRETÁRIO DO GEM", StudentPosition::GemSecretary),
        (
            "BATERISTA",
            StudentPosition::Unknown("BATERISTA".to_owned()),
        ),
    ] {
        assert_eq!(
            student_listed_as(role, "RJM", "VIOLINO").unwrap().position,
            position,
            "role {role:?}"
        );
    }
}

#[test]
fn html_markup_is_stripped_from_the_location() {
    assert_eq!(
        student_located_at(LOCATION).unwrap().location.description,
        "JARDIM PALMARES DO SUL | BR-SP-ARARAQUARA-SÃO CARLOS"
    );
}

#[test]
fn a_location_without_markup_is_unchanged() {
    assert_eq!(
        student_located_at("SOME PLAIN LOCATION")
            .unwrap()
            .location
            .description,
        "SOME PLAIN LOCATION"
    );
    assert_eq!(student_located_at("").unwrap().location.description, "");
}

#[test]
fn the_location_splits_into_congregation_and_municipality() {
    let location: Location = student_located_at(LOCATION).unwrap().location;

    assert_eq!(location.congregation, "JARDIM PALMARES DO SUL");
    assert_eq!(location.municipality, "SÃO CARLOS");
}

#[test]
fn a_hyphenated_municipality_stays_whole() {
    let location: Location = student_located_at("CENTRO | BR-SP-SOROCABA-EMBU-GUAÇU")
        .unwrap()
        .location;

    assert_eq!(location.municipality, "EMBU-GUAÇU");
}

#[test]
fn a_region_too_short_to_name_a_municipality_leaves_it_blank() {
    let location: Location = student_located_at("CENTRO | BR-SP").unwrap().location;

    assert_eq!(location.congregation, "CENTRO");
    assert_eq!(location.municipality, "");
}

fn listing_served(body: &str) -> Option<Result<Vec<Student>, StudentGatewayError>> {
    records_answered_with(ResponseTemplate::new(200), json_response(body))
}

fn records_answered_with(
    dashboard: ResponseTemplate,
    listing: ResponseTemplate,
) -> Option<Result<Vec<Student>, StudentGatewayError>> {
    smol::block_on(async {
        let mock_server: MockServer = sam_answering(dashboard, listing).await;

        gateway_for(&mock_server.uri(), StudentGatewaySamImpl::new)
            .ok()
            .map(|gateway| gateway.get_available_records())
    })
}

async fn sam_answering(dashboard: ResponseTemplate, listing: ResponseTemplate) -> MockServer {
    let mock_server: MockServer = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/painel"))
        .respond_with(dashboard)
        .mount(&mock_server)
        .await;
    Mock::given(method("GET"))
        .and(path("/alunos/listagem"))
        .respond_with(listing)
        .mount(&mock_server)
        .await;

    mock_server
}

fn json_response(body: &str) -> ResponseTemplate {
    ResponseTemplate::new(200)
        .set_body_string(body)
        .insert_header("Content-Type", "application/json")
}

struct FailingSamClient;

impl SamClient for FailingSamClient {
    fn login(&self, _credentials: &SamCredentials) -> Result<(), SamClientError> {
        Err(SamClientError::InvalidCredentials)
    }

    fn students(&self) -> Result<Vec<SamStudent>, SamClientError> {
        Err(SamClientError::InvalidCredentials)
    }

    fn student_lessons(&self, _student_id: &str) -> Result<StudentLessonsPage, SamClientError> {
        Err(SamClientError::InvalidCredentials)
    }
}

fn student_listed_as(role: &str, level: &str, instrument: &str) -> Option<Student> {
    student_listed(sam_student(role, level, instrument, LOCATION))
}

fn student_listed(row: SamStudent) -> Option<Student> {
    let gateway = StudentGatewaySamImpl::new(Arc::new(FakeSamClient::listing(vec![row])));

    gateway.get_available_records().ok()?.pop()
}

const fn musician(level: MusicianLevel, instrument: Option<Instrument>) -> StudentPosition {
    StudentPosition::Musician { level, instrument }
}

fn student_located_at(location: &str) -> Option<Student> {
    student_listed(sam_student("MÚSICO", "RJM", "VIOLINO", location))
}

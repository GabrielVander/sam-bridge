use std::sync::Arc;

use sam_portal::lessons::adapters::gateways::MusicianProfileGatewaySamImpl;
use shared_kernel::failure_kind::FailureKind;
use student::lessons::{MusicianProfile, MusicianProfileGateway, MusicianProfileGatewayError};
use student::musician::{Instrument, MusicianLevel, StudentId};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[path = "support/helpers.rs"]
mod support;
use support::{FakeSamClient, UNREACHABLE_SITE, failure_of, gateway_for, sam_student};

#[test]
fn a_musicians_level_and_instrument_are_read_from_the_listing() {
    let result = profile_served(
        r#"["1","PEDRO ÁLVARES CABRAL","SOMEWHERE","MÚSICO","VIOLINO","RJM","1","0"]"#,
        "1",
    );

    assert_eq!(
        result,
        Some(Ok(MusicianProfile {
            level: MusicianLevel::YouthService,
            instrument: Some(Instrument::Violin),
        }))
    );
}

#[test]
fn an_instrument_yet_to_be_defined_is_none() {
    let result = profile_served(
        r#"["1","PEDRO ÁLVARES CABRAL","SOMEWHERE","MÚSICO","A DEFINIR","CANDIDATO(A)","1","0"]"#,
        "1",
    );

    assert_eq!(
        result.map(|profile| profile.map(|profile| profile.instrument)),
        Some(Ok(None))
    );
}

#[test]
fn a_blank_instrument_column_is_none() {
    let result = profile_served(
        r#"["1","PEDRO ÁLVARES CABRAL","SOMEWHERE","MÚSICO","  ","CANDIDATO(A)","1","0"]"#,
        "1",
    );

    assert_eq!(
        result.map(|profile| profile.map(|profile| profile.instrument)),
        Some(Ok(None))
    );
}

#[test]
fn an_unknown_id_is_not_found() {
    let result = profile_served(
        r#"["1","PEDRO ÁLVARES CABRAL","SOMEWHERE","MÚSICO","VIOLINO","RJM","1","0"]"#,
        "does-not-exist",
    );

    assert_eq!(result, Some(Err(MusicianProfileGatewayError::NotFound)));
}

#[test]
fn an_organist_is_not_a_musician() {
    let result = profile_served(
        r#"["1","PEDRO ÁLVARES CABRAL","SOMEWHERE","ORGANISTA","A DEFINIR","RJM","1","0"]"#,
        "1",
    );

    assert_eq!(result, Some(Err(MusicianProfileGatewayError::NotAMusician)));
}

#[test]
fn an_expired_session_is_reported_with_its_kind_and_details() {
    smol::block_on(async {
        let mock_server: MockServer = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/painel"))
            .respond_with(ResponseTemplate::new(307))
            .mount(&mock_server)
            .await;

        let gateway: MusicianProfileGatewaySamImpl =
            gateway_for(&mock_server.uri(), MusicianProfileGatewaySamImpl::new)
                .expect("client should be built");

        let (kind, details) = failure_of(gateway.get_by_id(&StudentId::new("1".to_owned())))
            .expect("profile retrieval should have failed");

        assert_eq!(kind, FailureKind::SessionExpired);
        assert!(details.contains("Session expired"), "got: {details}");
    });
}

#[test]
fn an_unreachable_site_is_a_network_error_naming_the_operation() {
    let gateway: MusicianProfileGatewaySamImpl =
        gateway_for(UNREACHABLE_SITE, MusicianProfileGatewaySamImpl::new)
            .expect("client should be built");

    let (kind, details) = failure_of(gateway.get_by_id(&StudentId::new("1".to_owned())))
        .expect("profile retrieval should have failed");

    assert_eq!(kind, FailureKind::Transient);
    assert!(details.contains("dashboard"), "got: {details}");
}

#[test]
fn every_role_other_than_musician_is_not_a_musician() {
    for role in ["ORGANISTA", "SECRETÁRIO DO GEM", "BATERISTA"] {
        let result: Result<MusicianProfile, MusicianProfileGatewayError> =
            profile_of(role, "RJM", "VIOLINO");

        assert_eq!(
            result,
            Err(MusicianProfileGatewayError::NotAMusician),
            "role {role:?}"
        );
    }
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
        let result: Result<MusicianProfile, MusicianProfileGatewayError> =
            profile_of("MÚSICO", raw, "VIOLINO");

        assert_eq!(
            result,
            Ok(MusicianProfile {
                level,
                instrument: Some(Instrument::Violin),
            }),
            "level {raw:?}"
        );
    }
}

#[test]
fn instrument_voices_and_relatives_are_read_as_the_instrument_sam_lists() {
    for (raw, instrument) in [
        ("  SAXOFONE TENOR ", Instrument::TenorSaxophone),
        ("FLUGELHORN", Instrument::Flugelhorn),
        ("BANDOLIM", Instrument::Unknown("BANDOLIM".to_owned())),
    ] {
        let result: Result<MusicianProfile, MusicianProfileGatewayError> =
            profile_of("MÚSICO", "RJM", raw);

        assert_eq!(
            result.map(|profile| profile.instrument),
            Ok(Some(instrument)),
            "instrument {raw:?}"
        );
    }
}

fn profile_served(
    row_json: &str,
    id: &str,
) -> Option<Result<MusicianProfile, MusicianProfileGatewayError>> {
    smol::block_on(async {
        let mock_server: MockServer = MockServer::start().await;
        mount_listing(&mock_server, row_json).await;

        let gateway: MusicianProfileGatewaySamImpl =
            gateway_for(&mock_server.uri(), MusicianProfileGatewaySamImpl::new).ok()?;

        Some(gateway.get_by_id(&StudentId::new(id.to_owned())))
    })
}

async fn mount_listing(mock_server: &MockServer, row_json: &str) {
    Mock::given(method("GET"))
        .and(path("/painel"))
        .respond_with(ResponseTemplate::new(200))
        .mount(mock_server)
        .await;

    Mock::given(method("GET"))
        .and(path("/alunos/listagem"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(format!(
                    r#"{{"draw":"1","recordsTotal":1,"recordsFiltered":1,"data":[{row_json}]}}"#
                ))
                .insert_header("Content-Type", "application/json"),
        )
        .mount(mock_server)
        .await;
}

fn profile_of(
    role: &str,
    level: &str,
    instrument: &str,
) -> Result<MusicianProfile, MusicianProfileGatewayError> {
    let gateway: MusicianProfileGatewaySamImpl = MusicianProfileGatewaySamImpl::new(Arc::new(
        FakeSamClient::listing(vec![sam_student(role, level, instrument, "SOMEWHERE")]),
    ));

    gateway.get_by_id(&StudentId::new("99999".to_owned()))
}

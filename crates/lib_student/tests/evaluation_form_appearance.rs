#[path = "support/helpers.rs"]
mod support;

use std::sync::Arc;

use lib_student::evaluation_form::{
    CalendarDate, Evaluation, EvaluationFormRendererKrillaImpl, GenerateEvaluationFormUseCase,
    TestType,
};
use lib_student::musician::{Instrument, MusicianLevel, StudentId};
use lib_student::roster::{Location, Student, StudentPosition};
use support::{FakeStudentGateway, Region, share_of_ink_drawn_differently};

// Fonts with the same widths as the original ones still outline some letters a little differently.
const MOST_INK_DRAWN_DIFFERENTLY: f64 = 0.05;
const PRACTICAL_ONLY_MUSICIAN_TEST: &[u8] =
    include_bytes!("fixtures/practical_only_musician_test.pdf");
const FIRST_PAGE: usize = 0;

#[test]
fn the_header_looks_like_the_original_form() {
    let difference = share_of_ink_drawn_differently(
        practical_only_musician_test(),
        PRACTICAL_ONLY_MUSICIAN_TEST.to_vec(),
        FIRST_PAGE,
        Region {
            left: 0.0,
            top: 0.0,
            right: 595.0,
            bottom: 186.0,
        },
    );

    assert!(
        difference.is_some_and(|difference| difference <= MOST_INK_DRAWN_DIFFERENTLY),
        "{difference:?}"
    );
}

fn practical_only_musician_test() -> Vec<u8> {
    form_for(
        Student {
            id: StudentId::new("1".to_owned()),
            name: "Ana Beatriz Lima".to_owned(),
            position: StudentPosition::Musician {
                level: MusicianLevel::Candidate,
                instrument: Some(Instrument::Violin),
            },
            location: Location {
                description: "Vila Nery | BR-SP-Araraquara-São Carlos".to_owned(),
                congregation: "Vila Nery".to_owned(),
                municipality: "São Carlos".to_owned(),
            },
        },
        Evaluation::Test {
            test_type: TestType::OfficialService,
            practical_only: true,
            method_name: "Método Suzuki".to_owned(),
        },
    )
}

fn form_for(student: Student, evaluation: Evaluation) -> Vec<u8> {
    let id = student.id.clone();

    GenerateEvaluationFormUseCase::new(
        Arc::new(FakeStudentGateway::returning(Ok(vec![student]))),
        Arc::new(EvaluationFormRendererKrillaImpl::bundled()),
    )
    .execute(
        &id,
        CalendarDate {
            year: 2026,
            month: 3,
            day: 7,
        },
        evaluation,
    )
    .map_or_else(|_| Vec::new(), |form| form.pdf_bytes)
}

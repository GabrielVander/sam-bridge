use lib_student::evaluation_form::{
    EvaluationFormRenderer, EvaluationFormRendererKrillaImpl, EvaluationFormRenderingError,
    FormDocument, FormPage,
};
use pretty_assertions::assert_eq;

const A4: (f32, f32) = (595.28, 841.89);
const A5: (f32, f32) = (419.53, 595.28);

#[test]
fn each_form_page_becomes_a_pdf_page_of_its_size() {
    let pdf = rendered(&FormDocument {
        pages: vec![blank_page(A4), blank_page(A5)],
    });

    assert_eq!(pdf.and_then(|pdf| page_sizes(&pdf)), Some(vec![A4, A5]));
}

#[test]
fn a_page_without_area_is_reported_as_a_render_failure() {
    let result = EvaluationFormRendererKrillaImpl::bundled().render(&FormDocument {
        pages: vec![blank_page((0.0, A4.1))],
    });

    assert!(matches!(
        result,
        Err(EvaluationFormRenderingError::UnableToRender { .. })
    ));
}

fn rendered(document: &FormDocument) -> Option<lopdf::Document> {
    let pdf_bytes = EvaluationFormRendererKrillaImpl::bundled()
        .render(document)
        .ok()?;

    lopdf::Document::load_mem(&pdf_bytes).ok()
}

const fn blank_page((width, height): (f32, f32)) -> FormPage {
    FormPage { width, height }
}

fn page_sizes(pdf: &lopdf::Document) -> Option<Vec<(f32, f32)>> {
    pdf.get_pages()
        .values()
        .map(|page| {
            let media_box = pdf.get_dictionary(*page).ok()?.get(b"MediaBox").ok()?;
            match media_box.as_array().ok()?.as_slice() {
                [_, _, width, height] => Some((width.as_float().ok()?, height.as_float().ok()?)),
                _ => None,
            }
        })
        .collect()
}

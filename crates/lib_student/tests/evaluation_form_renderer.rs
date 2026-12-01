#[path = "support/helpers.rs"]
mod support;

use lib_student::evaluation_form::{
    Element, EvaluationFormRenderer, EvaluationFormRendererKrillaImpl,
    EvaluationFormRenderingError, FormDocument, FormImage, FormPage, Typeface, TypefaceFiles,
};
use pretty_assertions::assert_eq;
use support::{InkBounds, ink_on_first_page, lightness_on_first_page, near};

const A4: (f32, f32) = (595.28, 841.89);
const A5: (f32, f32) = (419.53, 595.28);
// The signature and the image header chunk, enough to read the size but not the picture.
const PNG_HEADER_LENGTH: usize = 33;
const CCB_LOGO: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/ccb_logo.png"));
// Glyphs start a little after the pen position, by their left side bearing.
const MAX_SIDE_BEARING_IN_EMS: f32 = 0.15;

#[test]
fn each_form_page_becomes_a_pdf_page_of_its_size() {
    let pdf = rendered(&FormDocument {
        pages: vec![blank_page(A4), blank_page(A5)],
    });

    assert_eq!(pdf.and_then(|pdf| page_sizes(&pdf)), Some(vec![A4, A5]));
}

#[test]
fn a_text_starts_at_its_position_and_sits_on_its_baseline() {
    let ink = ink_of(text("NOME", 12.0, 100.0, 200.0));

    assert!(
        ink.as_ref().is_some_and(|ink| {
            (100.0..MAX_SIDE_BEARING_IN_EMS.mul_add(12.0, 100.0)).contains(&ink.left)
                && near(ink.bottom, 200.0)
        }),
        "{ink:?}"
    );
}

#[test]
fn a_text_twice_the_size_is_drawn_twice_as_tall() {
    let small = ink_of(text("NOME", 10.0, 100.0, 200.0)).map(|ink| ink.height());
    let large = ink_of(text("NOME", 20.0, 100.0, 200.0)).map(|ink| ink.height());

    assert!(
        small
            .zip(large)
            .is_some_and(|(small, large)| near(large, 2.0 * small)),
        "{small:?} {large:?}"
    );
}

#[test]
fn a_text_that_fits_its_width_keeps_its_size() {
    let free = ink_of(text("NOME", 10.0, 100.0, 200.0));
    let fitted = ink_of(fitted_text("NOME", 10.0, 200.0));

    assert_eq!(fitted, free);
}

#[test]
fn a_text_wider_than_its_width_is_shrunk_just_enough_to_fit() {
    let width =
        ink_of(fitted_text("SAXOFONE SOPRANO CURVO", 10.0, 60.0)).map(|ink| ink.right - 100.0);

    assert!(
        width.is_some_and(|width| (57.0..=60.0).contains(&width)),
        "{width:?}"
    );
}

#[test]
fn texts_are_set_without_kerning_as_on_the_original_form() {
    let kernable = ink_of(text("AVAVAVAVAV", 20.0, 100.0, 200.0)).map(|ink| ink.right);
    let barely_kernable = ink_of(text("AAAAAVVVVV", 20.0, 100.0, 200.0)).map(|ink| ink.right);

    assert!(
        kernable
            .zip(barely_kernable)
            .is_some_and(|(kernable, barely_kernable)| near(kernable, barely_kernable)),
        "{kernable:?} {barely_kernable:?}"
    );
}

#[test]
fn each_typeface_of_the_form_is_drawn_with_its_metric_compatible_font() {
    let clones = [
        (Typeface::Arial, "LiberationSans"),
        (Typeface::ArialBold, "LiberationSans-Bold"),
        (Typeface::Calibri, "Carlito-Regular"),
        (Typeface::CalibriBold, "Carlito-Bold"),
        (Typeface::TimesNewRoman, "LiberationSerif"),
        (Typeface::TimesNewRomanBold, "LiberationSerif-Bold"),
        (Typeface::LiberationSansBold, "LiberationSans-Bold"),
    ];

    for (typeface, clone) in clones {
        assert_eq!(
            embedded_fonts(text_in(typeface)),
            Some(vec![clone.to_owned()]),
            "{typeface:?}"
        );
    }
}

#[test]
fn accented_and_non_latin_characters_survive() {
    let pdf = rendered(&FormDocument {
        pages: vec![FormPage {
            elements: vec![text("JOÃO ÇÉ ŁUKASZ", 10.0, 20.0, 40.0)],
            ..blank_page(A4)
        }],
    });

    assert!(
        pdf.and_then(|pdf| pdf.extract_text(&[1]).ok())
            .is_some_and(|text| text.contains("JOÃO ÇÉ ŁUKASZ"))
    );
}

#[test]
fn a_rectangle_is_filled_with_its_lightness_where_placed() {
    let lightness_at = |x: f32, y: f32| {
        lightness_on_page(
            Element::Rectangle {
                x: 100.0,
                y: 200.0,
                width: 50.0,
                height: 2.0,
                lightness: 217,
            },
            x,
            y,
        )
    };

    assert_eq!(lightness_at(125.0, 201.0), Some(217));
    assert_eq!(lightness_at(125.0, 204.0), Some(255));
    assert_eq!(lightness_at(152.0, 201.0), Some(255));
}

#[test]
fn a_rectangle_without_area_draws_nothing() {
    let pdf_bytes = EvaluationFormRendererKrillaImpl::bundled().render(&FormDocument {
        pages: vec![FormPage {
            elements: vec![Element::Rectangle {
                x: 10.0,
                y: 10.0,
                width: 0.0,
                height: 20.0,
                lightness: 0,
            }],
            ..blank_page(A4)
        }],
    });

    assert_eq!(pdf_bytes.map(ink_on_first_page), Ok(None));
}

#[test]
fn a_text_drawn_after_a_grey_rectangle_stays_black() {
    let pdf_bytes = EvaluationFormRendererKrillaImpl::bundled().render(&FormDocument {
        pages: vec![FormPage {
            elements: vec![
                Element::Rectangle {
                    x: 10.0,
                    y: 10.0,
                    width: 20.0,
                    height: 20.0,
                    lightness: 217,
                },
                text("NOME", 12.0, 100.0, 200.0),
            ],
            ..blank_page(A4)
        }],
    });

    assert!(pdf_bytes.ok().and_then(ink_on_first_page).is_some());
}

#[test]
fn the_ccb_logo_fills_its_box() {
    let ink = ink_of(logo());

    assert!(
        ink.as_ref().is_some_and(|ink| {
            (100.0..=104.0).contains(&ink.left)
                && (220.0..=224.0).contains(&ink.right)
                && (50.0..=54.0).contains(&ink.top)
                && (109.0..=113.0).contains(&ink.bottom)
        }),
        "{ink:?}"
    );
}

#[test]
fn an_image_without_area_draws_nothing() {
    let ink = ink_of(Element::Image {
        image: FormImage::CcbLogo,
        x: 100.0,
        y: 50.0,
        width: 124.0,
        height: 0.0,
    });

    assert_eq!(ink, None);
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

#[test]
fn an_unreadable_font_is_reported_as_a_render_failure() {
    let renderer = EvaluationFormRendererKrillaImpl::new(
        TypefaceFiles {
            calibri: b"not a font",
            ..TypefaceFiles::bundled()
        },
        CCB_LOGO,
    );

    let result = renderer.render(&page_with(text_in(Typeface::Calibri)));

    assert!(matches!(
        result,
        Err(EvaluationFormRenderingError::UnableToRender { .. })
    ));
}

#[test]
fn an_unreadable_logo_is_reported_as_a_render_failure() {
    let renderer = EvaluationFormRendererKrillaImpl::new(TypefaceFiles::bundled(), b"not a png");

    assert!(matches!(
        renderer.render(&page_with(logo())),
        Err(EvaluationFormRenderingError::UnableToRender { .. })
    ));
}

#[test]
fn a_logo_with_damaged_picture_data_is_reported_as_a_render_failure() {
    let header_only = CCB_LOGO.get(..PNG_HEADER_LENGTH).unwrap_or_default();
    let renderer = EvaluationFormRendererKrillaImpl::new(TypefaceFiles::bundled(), header_only);

    assert!(matches!(
        renderer.render(&page_with(logo())),
        Err(EvaluationFormRenderingError::UnableToRender { .. })
    ));
}

fn rendered(document: &FormDocument) -> Option<lopdf::Document> {
    let pdf_bytes = EvaluationFormRendererKrillaImpl::bundled()
        .render(document)
        .ok()?;

    lopdf::Document::load_mem(&pdf_bytes).ok()
}

fn ink_of(element: Element) -> Option<InkBounds> {
    let pdf_bytes = EvaluationFormRendererKrillaImpl::bundled()
        .render(&FormDocument {
            pages: vec![FormPage {
                width: A4.0,
                height: A4.1,
                elements: vec![element],
            }],
        })
        .ok()?;

    ink_on_first_page(pdf_bytes)
}

fn lightness_on_page(element: Element, x: f32, y: f32) -> Option<u8> {
    let pdf_bytes = EvaluationFormRendererKrillaImpl::bundled()
        .render(&FormDocument {
            pages: vec![FormPage {
                elements: vec![element],
                ..blank_page(A4)
            }],
        })
        .ok()?;

    lightness_on_first_page(pdf_bytes, x, y)
}

fn embedded_fonts(element: Element) -> Option<Vec<String>> {
    let pdf = rendered(&FormDocument {
        pages: vec![FormPage {
            elements: vec![element],
            ..blank_page(A4)
        }],
    })?;
    let page = *pdf.get_pages().get(&1)?;

    pdf.get_page_fonts(page)
        .ok()?
        .values()
        .map(|font| {
            let base_font = font.get(b"BaseFont").ok()?.as_name().ok()?;
            let (_subset_tag, name) = std::str::from_utf8(base_font).ok()?.split_once('+')?;
            Some(name.to_owned())
        })
        .collect()
}

fn text(text: &str, size: f32, x: f32, baseline: f32) -> Element {
    Element::Text {
        text: text.to_owned(),
        typeface: Typeface::Arial,
        size,
        x,
        baseline,
        fit_width: None,
    }
}

fn fitted_text(text: &str, size: f32, fit_width: f32) -> Element {
    Element::Text {
        text: text.to_owned(),
        typeface: Typeface::Arial,
        size,
        x: 100.0,
        baseline: 200.0,
        fit_width: Some(fit_width),
    }
}

fn text_in(typeface: Typeface) -> Element {
    Element::Text {
        text: "Nome".to_owned(),
        typeface,
        size: 10.0,
        x: 20.0,
        baseline: 40.0,
        fit_width: None,
    }
}

const fn logo() -> Element {
    Element::Image {
        image: FormImage::CcbLogo,
        x: 100.0,
        y: 50.0,
        width: 124.0,
        height: 63.0,
    }
}

fn page_with(element: Element) -> FormDocument {
    FormDocument {
        pages: vec![FormPage {
            elements: vec![element],
            ..blank_page(A4)
        }],
    }
}

const fn blank_page((width, height): (f32, f32)) -> FormPage {
    FormPage {
        width,
        height,
        elements: Vec::new(),
    }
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

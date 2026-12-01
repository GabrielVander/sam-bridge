mod typefaces;

use krilla::Document;
use krilla::color::luma;
use krilla::geom::{PathBuilder, Point, Rect, Size, Transform};
use krilla::image::Image;
use krilla::num::NormalizedF32;
use krilla::page::PageSettings;
use krilla::paint::{Fill, FillRule};
use krilla::surface::Surface;
use krilla::text::TextDirection;
use typefaces::{LoadedTypeface, Typefaces};

use crate::evaluation_form::{
    Element, EvaluationFormRenderer, EvaluationFormRenderingError, FormDocument, FormImage,
    FormPage,
};

const CCB_LOGO: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/ccb_logo.png"));

pub struct EvaluationFormRendererKrillaImpl;

impl EvaluationFormRendererKrillaImpl {
    #[must_use]
    pub const fn bundled() -> Self {
        Self
    }
}

impl EvaluationFormRenderer for EvaluationFormRendererKrillaImpl {
    fn render(&self, document: &FormDocument) -> Result<Vec<u8>, EvaluationFormRenderingError> {
        let mut pdf: Document = Document::new();
        let mut typefaces: Typefaces = Typefaces::default();

        for page in &document.pages {
            draw_page(&mut pdf, page, &mut typefaces)?;
        }
        pdf.finish()
            .map_err(|error| unable_to_render(format!("{error:?}")))
    }
}

fn draw_page(
    pdf: &mut Document,
    page: &FormPage,
    typefaces: &mut Typefaces,
) -> Result<(), EvaluationFormRenderingError> {
    let settings: PageSettings =
        PageSettings::from_wh(page.width, page.height).ok_or_else(|| {
            unable_to_render(format!(
                "a page of {} by {} points has no area",
                page.width, page.height
            ))
        })?;
    let mut pdf_page = pdf.start_page_with(settings);
    let mut surface: Surface = pdf_page.surface();

    for element in &page.elements {
        draw(&mut surface, element, typefaces)?;
    }
    surface.finish();
    pdf_page.finish();
    Ok(())
}

fn draw(
    surface: &mut Surface,
    element: &Element,
    typefaces: &mut Typefaces,
) -> Result<(), EvaluationFormRenderingError> {
    match element {
        Element::Text {
            text,
            typeface,
            size,
            x,
            baseline,
            fit_width,
        } => {
            let typeface: &LoadedTypeface = typefaces.get(*typeface)?;
            let size: f32 =
                fit_width.map_or(*size, |width| typeface.size_fitting(text, *size, width));

            surface.draw_text(
                Point::from_xy(*x, *baseline),
                typeface.font.clone(),
                size,
                text,
                false,
                TextDirection::Auto,
            );
        }
        Element::Rectangle {
            x,
            y,
            width,
            height,
            lightness,
        } => fill_rectangle(surface, *x, *y, *width, *height, *lightness),
        Element::Image {
            image,
            x,
            y,
            width,
            height,
        } => draw_image(surface, *image, *x, *y, *width, *height)?,
    }
    Ok(())
}

fn draw_image(
    surface: &mut Surface,
    image: FormImage,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
) -> Result<(), EvaluationFormRenderingError> {
    let png: &'static [u8] = match image {
        FormImage::CcbLogo => CCB_LOGO,
    };
    let picture: Image = Image::from_png(png.to_vec().into(), true)
        .map_err(|error| unable_to_render(format!("the {image:?} cannot be read: {error}")))?;

    if let Some(size) = Size::from_wh(width, height) {
        surface.push_transform(&Transform::from_translate(x, y));
        surface.draw_image(picture, size);
        surface.pop();
    }
    Ok(())
}

fn fill_rectangle(surface: &mut Surface, x: f32, y: f32, width: f32, height: f32, lightness: u8) {
    let mut path: PathBuilder = PathBuilder::new();
    if let Some(rect) = Rect::from_xywh(x, y, width, height) {
        path.push_rect(rect);
    }
    if let Some(path) = path.finish() {
        surface.set_fill(Some(Fill {
            paint: luma::Color::new(lightness).into(),
            opacity: NormalizedF32::ONE,
            rule: FillRule::default(),
        }));
        surface.draw_path(&path);
        surface.set_fill(None);
    }
}

const fn unable_to_render(details: String) -> EvaluationFormRenderingError {
    EvaluationFormRenderingError::UnableToRender { details }
}

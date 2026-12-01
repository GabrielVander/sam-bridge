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
pub use typefaces::TypefaceFiles;
use typefaces::{LoadedTypeface, Typefaces};

use crate::evaluation_form::{
    Element, EvaluationFormRenderer, EvaluationFormRenderingError, FormDocument, FormImage,
    FormPage, Typeface,
};

const CCB_LOGO: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/ccb_logo.png"));

pub struct EvaluationFormRendererKrillaImpl {
    typeface_files: TypefaceFiles,
    ccb_logo: &'static [u8],
}

impl EvaluationFormRendererKrillaImpl {
    #[must_use]
    pub const fn bundled() -> Self {
        Self::new(TypefaceFiles::bundled(), CCB_LOGO)
    }

    /// Draws with the given font files and CCB logo PNG.
    #[must_use]
    pub const fn new(typeface_files: TypefaceFiles, ccb_logo: &'static [u8]) -> Self {
        Self {
            typeface_files,
            ccb_logo,
        }
    }
}

impl EvaluationFormRenderer for EvaluationFormRendererKrillaImpl {
    fn render(&self, document: &FormDocument) -> Result<Vec<u8>, EvaluationFormRenderingError> {
        let mut pdf: Document = Document::new();
        let mut artwork: Artwork = Artwork {
            typefaces: Typefaces::new(self.typeface_files),
            ccb_logo: self.ccb_logo,
        };

        for page in &document.pages {
            artwork.draw_page(&mut pdf, page)?;
        }
        pdf.finish()
            .map_err(|error| unable_to_render(format!("{error:?}")))
    }
}

/// What one rendering draws with.
struct Artwork {
    typefaces: Typefaces,
    ccb_logo: &'static [u8],
}

impl Artwork {
    fn draw_page(
        &mut self,
        pdf: &mut Document,
        page: &FormPage,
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
            self.draw(&mut surface, element)?;
        }
        surface.finish();
        pdf_page.finish();
        Ok(())
    }

    fn draw(
        &mut self,
        surface: &mut Surface,
        element: &Element,
    ) -> Result<(), EvaluationFormRenderingError> {
        match element {
            Element::Text {
                text,
                typeface,
                size,
                x,
                baseline,
                fit_width,
            } => self.draw_text(
                surface,
                text,
                *typeface,
                *size,
                Point::from_xy(*x, *baseline),
                *fit_width,
            )?,
            Element::Rectangle {
                x,
                y,
                width,
                height,
                lightness,
            } => fill_rectangle(
                surface,
                Rect::from_xywh(*x, *y, *width, *height),
                *lightness,
            ),
            Element::Image {
                image,
                x,
                y,
                width,
                height,
            } => self.draw_image(
                surface,
                *image,
                Point::from_xy(*x, *y),
                Size::from_wh(*width, *height),
            )?,
        }
        Ok(())
    }

    fn draw_text(
        &mut self,
        surface: &mut Surface,
        text: &str,
        typeface: Typeface,
        size: f32,
        pen: Point,
        fit_width: Option<f32>,
    ) -> Result<(), EvaluationFormRenderingError> {
        let typeface: &LoadedTypeface = self.typefaces.get(typeface)?;
        let size: f32 = fit_width.map_or(size, |width| typeface.size_fitting(text, size, width));

        surface.draw_text(
            pen,
            typeface.font.clone(),
            size,
            text,
            false,
            TextDirection::Auto,
        );
        Ok(())
    }

    fn draw_image(
        &self,
        surface: &mut Surface,
        image: FormImage,
        corner: Point,
        size: Option<Size>,
    ) -> Result<(), EvaluationFormRenderingError> {
        let png: &'static [u8] = match image {
            FormImage::CcbLogo => self.ccb_logo,
        };
        let picture: Image = Image::from_png(png.to_vec().into(), true)
            .map_err(|error| unable_to_render(format!("the {image:?} cannot be read: {error}")))?;

        if let Some(size) = size {
            surface.push_transform(&Transform::from_translate(corner.x, corner.y));
            surface.draw_image(picture, size);
            surface.pop();
        }
        Ok(())
    }
}

fn fill_rectangle(surface: &mut Surface, rect: Option<Rect>, lightness: u8) {
    let mut path: PathBuilder = PathBuilder::new();
    if let Some(rect) = rect {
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

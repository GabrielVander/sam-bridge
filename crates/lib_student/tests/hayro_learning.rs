use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::Pdf;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{PixmapSettings, RenderCache, RenderSettings, render};
use krilla::Document;
use krilla::color::luma;
use krilla::geom::{PathBuilder, Rect};
use krilla::num::NormalizedF32;
use krilla::page::PageSettings;
use krilla::paint::{Fill, FillRule};
use pretty_assertions::assert_eq;

const LIGHT_GREY: u8 = 217;

#[test]
fn a_filled_rectangle_shows_its_grey_at_its_centre() {
    let pdf = Pdf::new(pdf_with_grey_rectangle().unwrap()).unwrap();
    let pixmap = render(
        &pdf.pages()[0],
        &RenderCache::new(),
        &InterpreterSettings::default(),
        &RenderSettings::default(),
        &PixmapSettings {
            x_scale: 1.0,
            y_scale: 1.0,
            bg_color: WHITE,
        },
    );
    let centre = pixmap.sample(50, 30);
    let outside = pixmap.sample(150, 30);

    assert_eq!(
        (centre.r, centre.g, centre.b),
        (LIGHT_GREY, LIGHT_GREY, LIGHT_GREY)
    );
    assert_eq!((outside.r, outside.g, outside.b), (255, 255, 255));
}

fn pdf_with_grey_rectangle() -> Option<Vec<u8>> {
    let mut document = Document::new();
    let mut page = document.start_page_with(PageSettings::from_wh(200.0, 100.0)?);
    let mut surface = page.surface();
    let mut rectangle = PathBuilder::new();
    rectangle.push_rect(Rect::from_xywh(10.0, 10.0, 80.0, 40.0)?);

    surface.set_fill(Some(Fill {
        paint: luma::Color::new(LIGHT_GREY).into(),
        opacity: NormalizedF32::ONE,
        rule: FillRule::default(),
    }));
    surface.draw_path(&rectangle.finish()?);
    surface.finish();
    page.finish();
    document.finish().ok()
}

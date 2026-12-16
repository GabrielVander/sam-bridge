#![allow(clippy::expect_used, clippy::unwrap_used)]
//! Learning tests: they pin how Typst behaves at the boundary the test request
//! form relies on, so an upgrade that changes it fails here first.

use pretty_assertions::assert_eq;
use typst::diag::{FileError, FileResult};
use typst::foundations::{Bytes, Datetime, Dict, Duration, IntoValue};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};
use typst_layout::PagedDocument;
use typst_pdf::PdfOptions;
use typst_render::RenderOptions;

const REGULAR_FONT: &[u8] = include_bytes!("../assets/fonts/LiberationSans-Regular.ttf");
const LOGO: &[u8] = include_bytes!("../assets/logo.png");
const POINTS_PER_INCH: f64 = 72.0;
const MILLIMETRES_PER_INCH: f64 = 25.4;
const HALF_A_MILLIMETRE: f64 = 0.5;

#[test]
fn a_page_sized_a4_compiles_to_one_page_of_210_by_297_millimetres() {
    let document = compile(&SourceWorld::of("#set page(paper: \"a4\")\nHello"));

    let pages = document.pages();
    let size = pages.first().expect("one page").frame.size();

    assert_eq!(pages.len(), 1);
    assert_measures_millimetres(size.x.to_pt(), 210.0);
    assert_measures_millimetres(size.y.to_pt(), 297.0);
}

#[test]
fn sys_inputs_reach_the_document_as_strings() {
    let world = SourceWorld::of("#sys.inputs.name").with_input("name", "Maria Silva");

    let text = pdf_text_of(&compile(&world));

    assert!(text.contains("Maria Silva"), "{text}");
}

#[test]
fn the_pdf_keeps_accented_text_extractable() {
    let text = pdf_text_of(&compile(&SourceWorld::of(
        "PEDIDO DE TESTE PARA MÚSICO, CONGREGAÇÃO",
    )));

    assert!(text.contains("MÚSICO, CONGREGAÇÃO"), "{text}");
}

#[test]
fn an_image_is_read_through_the_world_by_its_virtual_path() {
    let world = SourceWorld::of("#image(\"/logo.png\")").with_file("/logo.png", LOGO);

    let result = typst::compile::<PagedDocument>(&world).output;

    assert!(result.is_ok(), "{result:?}");
}

#[test]
fn a_missing_image_is_a_compile_error() {
    let result = typst::compile::<PagedDocument>(&SourceWorld::of("#image(\"/logo.png\")")).output;

    assert!(result.is_err());
}

#[test]
fn a_render_at_one_pixel_per_point_measures_the_page_in_points() {
    let document = compile(&SourceWorld::of("#set page(width: 100pt, height: 50pt)"));
    let options = RenderOptions {
        pixel_per_pt: 1.0.into(),
        render_bleed: false,
    };

    let pixmap = typst_render::render(document.pages().first().expect("one page"), &options);

    assert_eq!((pixmap.width(), pixmap.height()), (100, 50));
}

#[test]
fn a_render_encodes_as_png() {
    let document = compile(&SourceWorld::of("Hello"));

    let pixmap = typst_render::render(
        document.pages().first().expect("one page"),
        &RenderOptions::default(),
    );
    let png = pixmap.encode_png().expect("png");

    assert!(png.starts_with(b"\x89PNG"));
}

fn compile(world: &SourceWorld) -> PagedDocument {
    typst::compile::<PagedDocument>(world)
        .output
        .expect("compiles")
}

fn pdf_text_of(document: &PagedDocument) -> String {
    let pdf = typst_pdf::pdf(document, &PdfOptions::default()).expect("exports");

    pdf_extract::extract_text_from_mem(&pdf).expect("extracts")
}

fn assert_measures_millimetres(points: f64, millimetres: f64) {
    let measured = points / POINTS_PER_INCH * MILLIMETRES_PER_INCH;

    assert!(
        (measured - millimetres).abs() < HALF_A_MILLIMETRE,
        "{measured}mm is not {millimetres}mm"
    );
}

struct SourceWorld {
    library: LazyHash<Library>,
    inputs: Dict,
    book: LazyHash<FontBook>,
    fonts: Vec<Font>,
    main: Source,
    files: Vec<(FileId, Bytes)>,
}

impl SourceWorld {
    fn of(text: &str) -> Self {
        let fonts: Vec<Font> = Font::iter(Bytes::new(REGULAR_FONT)).collect();

        Self {
            library: LazyHash::new(Library::default()),
            inputs: Dict::new(),
            book: LazyHash::new(FontBook::from_fonts(&fonts)),
            fonts,
            main: Source::new(file_id("/main.typ"), text.to_owned()),
            files: Vec::new(),
        }
    }

    fn with_input(mut self, key: &str, value: &str) -> Self {
        self.inputs.insert(key.into(), value.into_value());
        self.library = LazyHash::new(Library::builder().with_inputs(self.inputs.clone()).build());
        self
    }

    fn with_file(mut self, path: &str, bytes: &'static [u8]) -> Self {
        self.files.push((file_id(path), Bytes::new(bytes)));
        self
    }
}

impl World for SourceWorld {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        &self.book
    }

    fn main(&self) -> FileId {
        self.main.id()
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main.id() {
            Ok(self.main.clone())
        } else {
            Err(FileError::AccessDenied)
        }
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        self.files
            .iter()
            .find(|(file, _)| *file == id)
            .map(|(_, bytes)| bytes.clone())
            .ok_or(FileError::AccessDenied)
    }

    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.get(index).cloned()
    }

    fn today(&self, _offset: Option<Duration>) -> Option<Datetime> {
        None
    }
}

fn file_id(path: &str) -> FileId {
    RootedPath::new(
        VirtualRoot::Project,
        VirtualPath::new(path).expect("valid path"),
    )
    .intern()
}

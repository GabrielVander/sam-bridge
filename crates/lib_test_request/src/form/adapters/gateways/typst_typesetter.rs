use std::fmt::Display;

use typst::diag::{FileError, FileResult, SourceDiagnostic};
use typst::foundations::{Bytes, Datetime, Dict, Duration, IntoValue};
use typst::layout::Abs;
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};
use typst_layout::PagedDocument;
use typst_pdf::PdfOptions;
use typst_render::RenderOptions;

use crate::form::{
    FormTemplate, FormTypesetterGateway, RenderedForm, RequestKind, TestRequest, TypesettingError,
};

const FONTS: [&[u8]; 2] = [
    include_bytes!("../../../../assets/fonts/LiberationSans-Regular.ttf"),
    include_bytes!("../../../../assets/fonts/LiberationSans-Bold.ttf"),
];
const TEMPLATE_PATH: &str = "/form.typ";
const PREVIEW_PIXELS_PER_POINT: f64 = 2.0;
const DATE_FORMAT: &str = "%d/%m/%Y";

pub struct TypstTypesetter {
    template: FormTemplate,
    fonts: Vec<Font>,
    book: LazyHash<FontBook>,
}

impl TypstTypesetter {
    #[must_use]
    pub fn new(template: FormTemplate) -> Self {
        let fonts: Vec<Font> = FONTS
            .into_iter()
            .flat_map(|font| Font::iter(Bytes::new(font)))
            .collect();

        Self {
            template,
            book: LazyHash::new(FontBook::from_fonts(&fonts)),
            fonts,
        }
    }
}

impl FormTypesetterGateway for TypstTypesetter {
    fn typeset(&self, request: &TestRequest) -> Result<RenderedForm, TypesettingError> {
        let world = FormWorld::filled_with(self, inputs_of(request))?;
        let document = typst::compile::<PagedDocument>(&world)
            .output
            .map_err(diagnosed)?;

        Ok(RenderedForm {
            pdf: typst_pdf::pdf(&document, &PdfOptions::default()).map_err(diagnosed)?,
            preview: preview_of(&document)?,
        })
    }
}

fn inputs_of(request: &TestRequest) -> Dict {
    let mut inputs = Dict::new();
    let date = request.date.format(DATE_FORMAT).to_string();

    for (key, value) in [
        ("date", &date),
        ("locality", &request.locality),
        ("student", &request.student),
        ("congregation", &request.congregation),
        ("instrument", &request.instrument),
        ("method", &request.method),
    ] {
        inputs.insert(key.into(), value.as_str().into_value());
    }
    inputs.insert("kind".into(), key_of(request.kind.as_ref()).into_value());
    if let Some(RequestKind::InstrumentChange { from, to }) = &request.kind {
        inputs.insert("from".into(), from.as_str().into_value());
        inputs.insert("to".into(), to.as_str().into_value());
    }
    inputs
}

const fn key_of(kind: Option<&RequestKind>) -> &'static str {
    match kind {
        Some(RequestKind::YouthMeeting) => "youth-meeting",
        Some(RequestKind::OfficialService) => "official-service",
        Some(RequestKind::InstrumentChange { .. }) => "instrument-change",
        None => "",
    }
}

fn diagnosed(diagnostics: impl IntoIterator<Item = SourceDiagnostic>) -> TypesettingError {
    failed(
        diagnostics
            .into_iter()
            .map(|diagnostic| diagnostic.message)
            .collect::<Vec<_>>()
            .join("; "),
    )
}

fn preview_of(document: &PagedDocument) -> Result<Vec<u8>, TypesettingError> {
    let options = RenderOptions {
        pixel_per_pt: PREVIEW_PIXELS_PER_POINT.into(),
        render_bleed: false,
    };

    typst_render::render_merged(document, &options, Abs::zero(), None)
        .encode_png()
        .map_err(failed)
}

fn failed(details: impl Display) -> TypesettingError {
    TypesettingError {
        details: details.to_string(),
    }
}

struct FormWorld<'a> {
    typesetter: &'a TypstTypesetter,
    library: LazyHash<Library>,
    template: Source,
    files: Vec<(FileId, Bytes)>,
}

impl<'a> FormWorld<'a> {
    fn filled_with(
        typesetter: &'a TypstTypesetter,
        inputs: Dict,
    ) -> Result<Self, TypesettingError> {
        Ok(Self {
            typesetter,
            library: LazyHash::new(Library::builder().with_inputs(inputs).build()),
            template: Source::new(file_at(TEMPLATE_PATH)?, typesetter.template.source.clone()),
            files: typesetter
                .template
                .files
                .iter()
                .map(|(path, bytes)| Ok((file_at(path)?, bytes.clone())))
                .collect::<Result<_, TypesettingError>>()?,
        })
    }
}

impl World for FormWorld<'_> {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        &self.typesetter.book
    }

    fn main(&self) -> FileId {
        self.template.id()
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        (id == self.template.id())
            .then(|| self.template.clone())
            .ok_or(FileError::AccessDenied)
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        self.files
            .iter()
            .find(|(file, _)| *file == id)
            .map(|(_, bytes)| bytes.clone())
            .ok_or(FileError::AccessDenied)
    }

    fn font(&self, index: usize) -> Option<Font> {
        self.typesetter.fonts.get(index).cloned()
    }

    fn today(&self, _offset: Option<Duration>) -> Option<Datetime> {
        None
    }
}

fn file_at(path: &str) -> Result<FileId, TypesettingError> {
    let path = VirtualPath::new(path).map_err(failed)?;

    Ok(RootedPath::new(VirtualRoot::Project, path).intern())
}

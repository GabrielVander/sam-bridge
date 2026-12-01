use std::collections::HashMap;
use std::collections::hash_map::Entry;

use krilla::text::{Font, GlyphId, KrillaGlyph};
use rustybuzz::{Face, Feature, GlyphBuffer, UnicodeBuffer, shape, ttf_parser::Tag};

use crate::evaluation_form::{EvaluationFormRenderingError, Typeface};

macro_rules! font_file {
    ($name:literal) => {
        include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/fonts/", $name))
    };
}

const LIBERATION_SANS: &[u8] = font_file!("LiberationSans-Regular.ttf");
const LIBERATION_SANS_BOLD: &[u8] = font_file!("LiberationSans-Bold.ttf");
const CARLITO: &[u8] = font_file!("Carlito-Regular.ttf");
const CARLITO_BOLD: &[u8] = font_file!("Carlito-Bold.ttf");
const LIBERATION_SERIF: &[u8] = font_file!("LiberationSerif-Regular.ttf");
const LIBERATION_SERIF_BOLD: &[u8] = font_file!("LiberationSerif-Bold.ttf");

/// The font file drawing each typeface of the form.
#[derive(Debug, Clone, Copy)]
pub struct TypefaceFiles {
    pub arial: &'static [u8],
    pub arial_bold: &'static [u8],
    pub calibri: &'static [u8],
    pub calibri_bold: &'static [u8],
    pub times_new_roman: &'static [u8],
    pub times_new_roman_bold: &'static [u8],
    pub liberation_sans_bold: &'static [u8],
}

impl TypefaceFiles {
    /// Freely licensed fonts with the same character widths as the faces they stand in for.
    #[must_use]
    pub const fn bundled() -> Self {
        Self {
            arial: LIBERATION_SANS,
            arial_bold: LIBERATION_SANS_BOLD,
            calibri: CARLITO,
            calibri_bold: CARLITO_BOLD,
            times_new_roman: LIBERATION_SERIF,
            times_new_roman_bold: LIBERATION_SERIF_BOLD,
            liberation_sans_bold: LIBERATION_SANS_BOLD,
        }
    }

    const fn file_for(&self, typeface: Typeface) -> &'static [u8] {
        match typeface {
            Typeface::Arial => self.arial,
            Typeface::ArialBold => self.arial_bold,
            Typeface::Calibri => self.calibri,
            Typeface::CalibriBold => self.calibri_bold,
            Typeface::TimesNewRoman => self.times_new_roman,
            Typeface::TimesNewRomanBold => self.times_new_roman_bold,
            Typeface::LiberationSansBold => self.liberation_sans_bold,
        }
    }
}

/// Loads each typeface at most once per rendered document.
pub struct Typefaces {
    files: TypefaceFiles,
    loaded: HashMap<Typeface, LoadedTypeface>,
}

impl Typefaces {
    pub fn new(files: TypefaceFiles) -> Self {
        Self {
            files,
            loaded: HashMap::new(),
        }
    }

    pub fn get(
        &mut self,
        typeface: Typeface,
    ) -> Result<&LoadedTypeface, EvaluationFormRenderingError> {
        Ok(match self.loaded.entry(typeface) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => {
                entry.insert(LoadedTypeface::of(typeface, self.files.file_for(typeface))?)
            }
        })
    }
}

pub struct LoadedTypeface {
    pub font: Font,
    face: Face<'static>,
}

impl LoadedTypeface {
    fn of(typeface: Typeface, file: &'static [u8]) -> Result<Self, EvaluationFormRenderingError> {
        Font::new(file.to_vec().into(), 0)
            .zip(Face::from_slice(file, 0))
            .map(|(font, face)| Self { font, face })
            .ok_or_else(|| EvaluationFormRenderingError::UnableToRender {
                details: format!("the font for {typeface:?} cannot be read"),
            })
    }

    /// The glyphs of a text, positioned in ems as the original form sets them.
    pub fn glyphs(&self, text: &str) -> Vec<KrillaGlyph> {
        let shaped: GlyphBuffer = self.shaped(text);
        let clusters: Vec<usize> = shaped
            .glyph_infos()
            .iter()
            .map(|info| usize::try_from(info.cluster).unwrap_or(text.len()))
            .chain([text.len()])
            .collect();

        shaped
            .glyph_infos()
            .iter()
            .zip(shaped.glyph_positions())
            .zip(clusters.windows(2))
            .map(|((info, position), cluster)| {
                let range = cluster.first().copied().unwrap_or_default()
                    ..cluster.last().copied().unwrap_or_default();
                KrillaGlyph::new(
                    GlyphId::new(info.glyph_id),
                    self.in_ems(position.x_advance),
                    self.in_ems(position.x_offset),
                    self.in_ems(position.y_offset),
                    self.in_ems(position.y_advance),
                    range,
                    None,
                )
            })
            .collect()
    }

    pub fn size_fitting(&self, text: &str, size: f32, width: f32) -> f32 {
        let width_at_size: f32 = self.width_in_ems(text) * size;

        if width_at_size > width {
            size * width / width_at_size
        } else {
            size
        }
    }

    fn width_in_ems(&self, text: &str) -> f32 {
        self.shaped(text)
            .glyph_positions()
            .iter()
            .map(|position| self.in_ems(position.x_advance))
            .sum()
    }

    fn shaped(&self, text: &str) -> GlyphBuffer {
        let mut buffer: UnicodeBuffer = UnicodeBuffer::new();
        buffer.push_str(text);
        // The original form was set without kerning.
        let no_kerning: Feature = Feature::new(Tag::from_bytes(b"kern"), 0, ..);

        shape(&self.face, &[no_kerning], buffer)
    }

    fn in_ems(&self, units: i32) -> f32 {
        f32::from(i16::try_from(units).unwrap_or(i16::MAX))
            / f32::from(u16::try_from(self.face.units_per_em()).unwrap_or(u16::MAX))
    }
}

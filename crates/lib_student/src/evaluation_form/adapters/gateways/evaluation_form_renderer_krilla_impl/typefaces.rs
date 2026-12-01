use std::collections::HashMap;
use std::collections::hash_map::Entry;

use krilla::text::Font;
use rustybuzz::{Face, UnicodeBuffer, shape};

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

/// Loads each typeface at most once per rendered document.
#[derive(Default)]
pub struct Typefaces {
    loaded: HashMap<Typeface, LoadedTypeface>,
}

impl Typefaces {
    pub fn get(
        &mut self,
        typeface: Typeface,
    ) -> Result<&LoadedTypeface, EvaluationFormRenderingError> {
        Ok(match self.loaded.entry(typeface) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => entry.insert(LoadedTypeface::of(typeface)?),
        })
    }
}

pub struct LoadedTypeface {
    pub font: Font,
    face: Face<'static>,
}

impl LoadedTypeface {
    fn of(typeface: Typeface) -> Result<Self, EvaluationFormRenderingError> {
        let file: &'static [u8] = font_file_for(typeface);

        Font::new(file.to_vec().into(), 0)
            .zip(Face::from_slice(file, 0))
            .map(|(font, face)| Self { font, face })
            .ok_or_else(|| EvaluationFormRenderingError::UnableToRender {
                details: format!("the font for {typeface:?} cannot be read"),
            })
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
        let mut buffer: UnicodeBuffer = UnicodeBuffer::new();
        buffer.push_str(text);

        shape(&self.face, &[], buffer)
            .glyph_positions()
            .iter()
            .map(|position| f32::from(i16::try_from(position.x_advance).unwrap_or(i16::MAX)))
            .sum::<f32>()
            / f32::from(u16::try_from(self.face.units_per_em()).unwrap_or(u16::MAX))
    }
}

// Each clone has the same character widths as the face it stands in for.
const fn font_file_for(typeface: Typeface) -> &'static [u8] {
    match typeface {
        Typeface::Arial => LIBERATION_SANS,
        Typeface::ArialBold | Typeface::LiberationSansBold => LIBERATION_SANS_BOLD,
        Typeface::Calibri => CARLITO,
        Typeface::CalibriBold => CARLITO_BOLD,
        Typeface::TimesNewRoman => LIBERATION_SERIF,
        Typeface::TimesNewRomanBold => LIBERATION_SERIF_BOLD,
    }
}

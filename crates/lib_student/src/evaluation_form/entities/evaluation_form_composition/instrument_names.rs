use crate::musician::Instrument;

/// How the form names each instrument.
pub fn instrument_name(instrument: &Instrument) -> &str {
    match instrument {
        Instrument::Violin => "VIOLINO",
        Instrument::Viola => "VIOLA",
        Instrument::Cello => "VIOLONCELO",
        Instrument::Flute => "FLAUTA",
        Instrument::Oboe => "OBOÉ",
        Instrument::Bassoon => "FAGOTE",
        Instrument::Clarinet => "CLARINETE",
        Instrument::AltoClarinet => "CLARINETE ALTO",
        Instrument::BassClarinet => "CLARINETE BAIXO",
        Instrument::AltoSaxophone => "SAXOFONE ALTO",
        Instrument::CurvedSopranoSaxophone => "SAXOFONE SOPRANO CURVO",
        Instrument::StraightSopranoSaxophone => "SAXOFONE SOPRANO RETO",
        Instrument::TenorSaxophone => "SAXOFONE TENOR",
        Instrument::Trumpet => "TROMPETE",
        Instrument::Cornet => "CORNET",
        Instrument::Flugelhorn => "FLUGELHORN",
        Instrument::FrenchHorn => "TROMPA",
        Instrument::Trombone => "TROMBONE",
        Instrument::Euphonium => "EUPHONIUM",
        Instrument::Tuba => "TUBA",
        Instrument::EnglishHorn => "CORNE INGLÊS",
        Instrument::ContraltoViolin => "VIOLINO CONTRALTO",
        Instrument::Unknown(raw) => raw,
    }
}

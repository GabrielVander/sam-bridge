#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MethodBook {
    Laoureux1,
    Laoureux3,
    Ccb,
    HansSitt1,
    BrittenViolin1,
    BeginningStringsViola,
    BertaVolmer1,
    ATuneADay3,
    BrittenViola1,
    BeginningStringsCello,
    Dotzauer1,
    Dotzauer2,
    BrittenCello1,
    Pares,
    Galli,
    AlmeidaDiasFlute,
    RubankOboe1,
    RubankOboe2,
    GiampieriOboe,
    GiampieriBassoon,
    Weissenborn,
    GiampieriClarinet,
    DomingosPecci,
    GalperClarinet1,
    GalperClarinet2,
    NaborPiresCamargo,
    GalperAltoBass1,
    GalperAltoBass2,
    GiampieriSaxophone,
    AmadeuRussoSaxophone,
    AlmeidaDiasSaxophone,
    RubankTrumpet,
    Getchel2,
    AmadeuRussoBrass,
    AlmeidaDiasTrumpet,
    RubankElementaryHorn,
    RubankIntermediateHorn,
    AlmeidaDiasHorn,
    RubankTrombone,
    AlmeidaDiasTrombone,
    RubankTuba,
    AlmeidaDiasTuba,
}

impl MethodBook {
    /// The name teachers know the book by, whatever its edition or instrument.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Laoureux1 | Self::Laoureux3 => "LAOUREUX",
            Self::Ccb => "SCHMOLL",
            Self::HansSitt1 => "HANS SITT",
            Self::BrittenViolin1 | Self::BrittenViola1 | Self::BrittenCello1 => "BRITTEN",
            Self::BeginningStringsViola | Self::BeginningStringsCello => "BEGINNING STRINGS",
            Self::BertaVolmer1 => "BERTA VOLMER",
            Self::ATuneADay3 => "A TUNE A DAY",
            Self::Dotzauer1 | Self::Dotzauer2 => "DOTZAUER",
            Self::Pares => "PARÉS",
            Self::Galli => "GALLI",
            Self::AlmeidaDiasFlute
            | Self::AlmeidaDiasSaxophone
            | Self::AlmeidaDiasTrumpet
            | Self::AlmeidaDiasHorn
            | Self::AlmeidaDiasTrombone
            | Self::AlmeidaDiasTuba => "ALMEIDA DIAS",
            Self::RubankOboe1
            | Self::RubankOboe2
            | Self::RubankTrumpet
            | Self::RubankElementaryHorn
            | Self::RubankIntermediateHorn
            | Self::RubankTrombone
            | Self::RubankTuba => "RUBANK",
            Self::GiampieriOboe
            | Self::GiampieriBassoon
            | Self::GiampieriClarinet
            | Self::GiampieriSaxophone => "GIAMPIERI",
            Self::Weissenborn => "WEISSENBORN",
            Self::DomingosPecci => "DOMINGOS PECCI",
            Self::GalperClarinet1
            | Self::GalperClarinet2
            | Self::GalperAltoBass1
            | Self::GalperAltoBass2 => "GALPER",
            Self::NaborPiresCamargo => "NABOR PIRES",
            Self::AmadeuRussoSaxophone | Self::AmadeuRussoBrass => "AMADEU RUSSO",
            Self::Getchel2 => "GETCHEL",
        }
    }
}

use crate::lessons::domain::entities::{
    InstrumentRequirements, MethodAlternative, MethodBook, MethodComponent, MethodMilestone,
    ProgressionLevel, TestRequirement, TheoryRequirement,
};
use crate::musician::domain::entities::Instrument;

const THEORY_PHASE_FOR_OFFICIAL_LEVELS: u32 = 16;
const THEORY_PHASE_FOR_EARLIER_LEVELS: u32 = 12;

impl InstrumentRequirements {
    #[must_use]
    pub fn for_instrument(instrument: &Instrument) -> Option<Self> {
        match instrument {
            Instrument::Violin => Some(Self::violin()),
            Instrument::Viola => Some(Self::viola()),
            Instrument::Cello => Some(Self::cello()),
            Instrument::Flute => Some(Self::flute()),
            Instrument::Oboe => Some(Self::oboe()),
            Instrument::Bassoon => Some(Self::bassoon()),
            Instrument::Clarinet => Some(Self::clarinet()),
            Instrument::BassClarinet => Some(Self::bass_clarinet()),
            Instrument::AltoSaxophone
            | Instrument::CurvedSopranoSaxophone
            | Instrument::StraightSopranoSaxophone
            | Instrument::TenorSaxophone => Some(Self::saxophone()),
            Instrument::Trumpet | Instrument::Cornet | Instrument::Flugelhorn => {
                Some(Self::trumpet())
            }
            Instrument::FrenchHorn => Some(Self::french_horn()),
            Instrument::Trombone | Instrument::Euphonium => Some(Self::trombone_or_euphonium()),
            Instrument::Tuba => Some(Self::tuba()),
            Instrument::AltoClarinet
            | Instrument::EnglishHorn
            | Instrument::ContraltoViolin
            | Instrument::Unknown(_) => None,
        }
    }

    fn violin() -> Self {
        Self {
            tests: vec![
                test(
                    ProgressionLevel::YouthService,
                    vec![
                        alternative(vec![component(MethodBook::Laoureux1, page(35))]),
                        alternative(vec![
                            component(MethodBook::Ccb, page_and_lesson(46, 113)),
                            component(MethodBook::HansSitt1, lesson(6)),
                        ]),
                        alternative(vec![component(MethodBook::BrittenViolin1, page(40))]),
                    ],
                ),
                test(
                    ProgressionLevel::OfficialService,
                    vec![
                        alternative(vec![
                            component(MethodBook::Laoureux1, complete()),
                            component(MethodBook::Laoureux3, page(15)),
                        ]),
                        alternative(vec![
                            component(MethodBook::Ccb, page_and_lesson(67, 162)),
                            component(MethodBook::HansSitt1, lesson(14)),
                        ]),
                        alternative(vec![component(MethodBook::BrittenViolin1, page(55))]),
                    ],
                ),
                test(
                    ProgressionLevel::Officialized,
                    vec![
                        alternative(vec![
                            component(MethodBook::Laoureux1, complete()),
                            component(MethodBook::Laoureux3, unmeasured()),
                        ]),
                        alternative(vec![
                            component(MethodBook::Ccb, complete()),
                            component(MethodBook::HansSitt1, complete()),
                        ]),
                        alternative(vec![component(MethodBook::BrittenViolin1, complete())]),
                    ],
                ),
            ],
        }
    }

    fn viola() -> Self {
        Self {
            tests: vec![
                test(
                    ProgressionLevel::YouthService,
                    vec![
                        alternative(vec![
                            component(MethodBook::BeginningStringsViola, lesson(6)),
                            component(MethodBook::BertaVolmer1, page(31)),
                        ]),
                        alternative(vec![component(MethodBook::BrittenViola1, page(40))]),
                    ],
                ),
                test(
                    ProgressionLevel::OfficialService,
                    vec![
                        alternative(vec![
                            component(MethodBook::BertaVolmer1, page(62)),
                            component(MethodBook::ATuneADay3, page(16)),
                        ]),
                        alternative(vec![component(MethodBook::BrittenViola1, page(55))]),
                    ],
                ),
                test(
                    ProgressionLevel::Officialized,
                    vec![
                        alternative(vec![
                            component(MethodBook::BertaVolmer1, complete()),
                            component(MethodBook::ATuneADay3, complete()),
                        ]),
                        alternative(vec![component(MethodBook::BrittenViola1, complete())]),
                    ],
                ),
            ],
        }
    }

    fn cello() -> Self {
        Self {
            tests: vec![
                test(
                    ProgressionLevel::YouthService,
                    vec![
                        alternative(vec![
                            component(MethodBook::BeginningStringsCello, lesson(6)),
                            component(MethodBook::Dotzauer1, page_and_lesson(34, 80)),
                        ]),
                        alternative(vec![component(MethodBook::BrittenCello1, page(40))]),
                    ],
                ),
                test(
                    ProgressionLevel::OfficialService,
                    vec![
                        alternative(vec![
                            component(MethodBook::Dotzauer1, complete()),
                            component(MethodBook::Dotzauer2, page_and_lesson(3, 111)),
                        ]),
                        alternative(vec![component(MethodBook::BrittenCello1, page(52))]),
                    ],
                ),
                test(
                    ProgressionLevel::Officialized,
                    vec![
                        alternative(vec![
                            component(MethodBook::Dotzauer1, complete()),
                            component(MethodBook::Dotzauer2, page_and_lesson(19, 154)),
                        ]),
                        alternative(vec![component(MethodBook::BrittenCello1, complete())]),
                    ],
                ),
            ],
        }
    }

    fn flute() -> Self {
        Self {
            tests: vec![
                test(
                    ProgressionLevel::YouthService,
                    vec![
                        alternative(vec![component(MethodBook::Pares, lesson(41))]),
                        alternative(vec![component(MethodBook::Galli, page(41))]),
                        alternative(vec![component(MethodBook::AlmeidaDiasFlute, phase(13))]),
                    ],
                ),
                test(
                    ProgressionLevel::OfficialService,
                    vec![
                        alternative(vec![component(MethodBook::Pares, lesson(62))]),
                        alternative(vec![component(MethodBook::Galli, complete())]),
                        alternative(vec![component(MethodBook::AlmeidaDiasFlute, phase(25))]),
                    ],
                ),
                test(
                    ProgressionLevel::Officialized,
                    vec![
                        alternative(vec![component(MethodBook::Pares, complete())]),
                        alternative(vec![component(MethodBook::Galli, complete())]),
                        alternative(vec![component(MethodBook::AlmeidaDiasFlute, complete())]),
                    ],
                ),
            ],
        }
    }

    fn oboe() -> Self {
        Self {
            tests: vec![
                test(
                    ProgressionLevel::YouthService,
                    vec![
                        alternative(vec![component(MethodBook::RubankOboe1, complete())]),
                        alternative(vec![component(MethodBook::GiampieriOboe, page(21))]),
                    ],
                ),
                test(
                    ProgressionLevel::OfficialService,
                    vec![
                        alternative(vec![component(MethodBook::RubankOboe2, page(16))]),
                        alternative(vec![component(MethodBook::GiampieriOboe, page(30))]),
                    ],
                ),
                test(
                    ProgressionLevel::Officialized,
                    vec![
                        alternative(vec![component(MethodBook::RubankOboe2, page(30))]),
                        alternative(vec![component(MethodBook::GiampieriOboe, page(50))]),
                    ],
                ),
            ],
        }
    }

    fn bassoon() -> Self {
        Self {
            tests: vec![
                test(
                    ProgressionLevel::YouthService,
                    vec![
                        alternative(vec![component(MethodBook::GiampieriBassoon, page(18))]),
                        alternative(vec![component(MethodBook::Weissenborn, module(12))]),
                    ],
                ),
                test(
                    ProgressionLevel::OfficialService,
                    vec![
                        alternative(vec![component(MethodBook::GiampieriBassoon, page(26))]),
                        alternative(vec![component(MethodBook::Weissenborn, module(18))]),
                    ],
                ),
                test(
                    ProgressionLevel::Officialized,
                    vec![
                        alternative(vec![component(MethodBook::GiampieriBassoon, page(43))]),
                        alternative(vec![component(MethodBook::Weissenborn, module(22))]),
                    ],
                ),
            ],
        }
    }

    fn clarinet() -> Self {
        Self {
            tests: vec![
                test(
                    ProgressionLevel::YouthService,
                    vec![
                        alternative(vec![component(MethodBook::GiampieriClarinet, page(28))]),
                        alternative(vec![component(MethodBook::DomingosPecci, page(29))]),
                        alternative(vec![component(MethodBook::GalperClarinet1, unmeasured())]),
                    ],
                ),
                test(
                    ProgressionLevel::OfficialService,
                    vec![
                        alternative(vec![component(MethodBook::GiampieriClarinet, page(41))]),
                        alternative(vec![component(MethodBook::DomingosPecci, page(36))]),
                        alternative(vec![component(MethodBook::NaborPiresCamargo, lesson(36))]),
                        alternative(vec![
                            component(MethodBook::GalperClarinet1, complete()),
                            component(MethodBook::GalperClarinet2, page(18)),
                        ]),
                    ],
                ),
                test(
                    ProgressionLevel::Officialized,
                    vec![
                        alternative(vec![component(MethodBook::GiampieriClarinet, page(63))]),
                        alternative(vec![component(MethodBook::DomingosPecci, complete())]),
                        alternative(vec![component(MethodBook::NaborPiresCamargo, complete())]),
                        alternative(vec![
                            component(MethodBook::GalperClarinet1, complete()),
                            component(MethodBook::GalperClarinet2, page(29)),
                        ]),
                    ],
                ),
            ],
        }
    }

    fn bass_clarinet() -> Self {
        Self {
            tests: vec![
                test(
                    ProgressionLevel::YouthService,
                    vec![
                        alternative(vec![component(MethodBook::GiampieriClarinet, page(28))]),
                        alternative(vec![component(MethodBook::GalperAltoBass1, unmeasured())]),
                    ],
                ),
                test(
                    ProgressionLevel::OfficialService,
                    vec![
                        alternative(vec![component(MethodBook::GiampieriClarinet, page(36))]),
                        alternative(vec![
                            component(MethodBook::GalperAltoBass1, complete()),
                            component(MethodBook::GalperAltoBass2, page(18)),
                        ]),
                    ],
                ),
                test(
                    ProgressionLevel::Officialized,
                    vec![
                        alternative(vec![component(MethodBook::GiampieriClarinet, complete())]),
                        alternative(vec![
                            component(MethodBook::GalperAltoBass1, complete()),
                            component(MethodBook::GalperAltoBass2, page(29)),
                        ]),
                    ],
                ),
            ],
        }
    }

    fn saxophone() -> Self {
        Self {
            tests: vec![
                test(
                    ProgressionLevel::YouthService,
                    vec![
                        alternative(vec![component(MethodBook::GiampieriSaxophone, page(21))]),
                        alternative(vec![component(MethodBook::AmadeuRussoSaxophone, page(25))]),
                        alternative(vec![component(MethodBook::AlmeidaDiasSaxophone, phase(13))]),
                    ],
                ),
                test(
                    ProgressionLevel::OfficialService,
                    vec![
                        alternative(vec![component(MethodBook::GiampieriSaxophone, page(30))]),
                        alternative(vec![component(MethodBook::AmadeuRussoSaxophone, page(40))]),
                        alternative(vec![component(MethodBook::AlmeidaDiasSaxophone, phase(25))]),
                    ],
                ),
                test(
                    ProgressionLevel::Officialized,
                    vec![
                        alternative(vec![component(MethodBook::GiampieriSaxophone, page(50))]),
                        alternative(vec![component(MethodBook::AmadeuRussoSaxophone, page(55))]),
                        alternative(vec![component(
                            MethodBook::AlmeidaDiasSaxophone,
                            complete(),
                        )]),
                    ],
                ),
            ],
        }
    }

    fn trumpet() -> Self {
        Self {
            tests: vec![
                test(
                    ProgressionLevel::YouthService,
                    vec![alternative(vec![component(
                        MethodBook::RubankTrumpet,
                        complete(),
                    )])],
                ),
                test(
                    ProgressionLevel::OfficialService,
                    vec![
                        alternative(vec![component(
                            MethodBook::Getchel2,
                            exercise_range(65, 94),
                        )]),
                        alternative(vec![component(MethodBook::AmadeuRussoBrass, page(30))]),
                        alternative(vec![component(MethodBook::AlmeidaDiasTrumpet, phase(25))]),
                    ],
                ),
                test(
                    ProgressionLevel::Officialized,
                    vec![
                        alternative(vec![component(MethodBook::Getchel2, complete())]),
                        alternative(vec![component(MethodBook::AmadeuRussoBrass, page(41))]),
                        alternative(vec![component(MethodBook::AlmeidaDiasTrumpet, complete())]),
                    ],
                ),
            ],
        }
    }

    fn french_horn() -> Self {
        Self {
            tests: vec![
                test(
                    ProgressionLevel::YouthService,
                    vec![alternative(vec![
                        component(MethodBook::RubankElementaryHorn, complete()),
                        component(MethodBook::AlmeidaDiasHorn, lesson(73)),
                    ])],
                ),
                test(
                    ProgressionLevel::OfficialService,
                    vec![alternative(vec![
                        component(MethodBook::RubankElementaryHorn, complete()),
                        component(MethodBook::RubankIntermediateHorn, complete()),
                        component(MethodBook::AlmeidaDiasHorn, lesson(105)),
                    ])],
                ),
                test(
                    ProgressionLevel::Officialized,
                    vec![alternative(vec![
                        component(MethodBook::RubankElementaryHorn, complete()),
                        component(MethodBook::RubankIntermediateHorn, complete()),
                        component(MethodBook::AlmeidaDiasHorn, complete()),
                    ])],
                ),
            ],
        }
    }

    fn trombone_or_euphonium() -> Self {
        Self {
            tests: vec![
                test(
                    ProgressionLevel::YouthService,
                    vec![
                        alternative(vec![component(MethodBook::RubankTrombone, page(24))]),
                        alternative(vec![component(MethodBook::AlmeidaDiasTrombone, phase(13))]),
                    ],
                ),
                test(
                    ProgressionLevel::OfficialService,
                    vec![
                        alternative(vec![component(MethodBook::RubankTrombone, page(37))]),
                        alternative(vec![component(MethodBook::AlmeidaDiasTrombone, phase(25))]),
                    ],
                ),
                test(
                    ProgressionLevel::Officialized,
                    vec![
                        alternative(vec![component(MethodBook::RubankTrombone, page(48))]),
                        alternative(vec![component(MethodBook::AlmeidaDiasTrombone, complete())]),
                    ],
                ),
            ],
        }
    }

    fn tuba() -> Self {
        Self {
            tests: vec![
                test(
                    ProgressionLevel::YouthService,
                    vec![
                        alternative(vec![component(MethodBook::RubankTuba, page(24))]),
                        alternative(vec![component(MethodBook::AlmeidaDiasTuba, phase(13))]),
                    ],
                ),
                test(
                    ProgressionLevel::OfficialService,
                    vec![
                        alternative(vec![component(MethodBook::RubankTuba, page(37))]),
                        alternative(vec![component(MethodBook::AlmeidaDiasTuba, phase(25))]),
                    ],
                ),
                test(
                    ProgressionLevel::Officialized,
                    vec![
                        alternative(vec![component(MethodBook::RubankTuba, page(48))]),
                        alternative(vec![component(MethodBook::AlmeidaDiasTuba, complete())]),
                    ],
                ),
            ],
        }
    }
}

const fn test(
    level: ProgressionLevel,
    method_alternatives: Vec<MethodAlternative>,
) -> TestRequirement {
    TestRequirement {
        theory: theory_for(level),
        method_alternatives,
        level,
    }
}

const fn theory_for(level: ProgressionLevel) -> TheoryRequirement {
    match level {
        ProgressionLevel::Officialized | ProgressionLevel::OfficialService => TheoryRequirement {
            msa_phase: THEORY_PHASE_FOR_OFFICIAL_LEVELS,
        },
        _ => TheoryRequirement {
            msa_phase: THEORY_PHASE_FOR_EARLIER_LEVELS,
        },
    }
}

const fn alternative(components: Vec<MethodComponent>) -> MethodAlternative {
    MethodAlternative { components }
}

const fn component(book: MethodBook, milestone: MethodMilestone) -> MethodComponent {
    MethodComponent { book, milestone }
}

const fn page(n: u32) -> MethodMilestone {
    MethodMilestone::Page(n)
}

const fn lesson(n: u32) -> MethodMilestone {
    MethodMilestone::Lesson(n)
}

const fn page_and_lesson(page: u32, lesson: u32) -> MethodMilestone {
    MethodMilestone::PageAndLesson { page, lesson }
}

const fn phase(n: u32) -> MethodMilestone {
    MethodMilestone::Phase(n)
}

const fn module(n: u32) -> MethodMilestone {
    MethodMilestone::Module(n)
}

const fn exercise_range(from: u32, to: u32) -> MethodMilestone {
    MethodMilestone::ExerciseRange { from, to }
}

const fn complete() -> MethodMilestone {
    MethodMilestone::Complete
}

const fn unmeasured() -> MethodMilestone {
    MethodMilestone::Unmeasured
}

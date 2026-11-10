use student::domain::entities::MethodBook;

#[test]
fn every_method_book_goes_by_the_name_teachers_know_it_by() {
    let names = [
        (MethodBook::Laoureux1, "LAOUREUX"),
        (MethodBook::Laoureux3, "LAOUREUX"),
        (MethodBook::Ccb, "SCHMOLL"),
        (MethodBook::HansSitt1, "HANS SITT"),
        (MethodBook::BrittenViolin1, "BRITTEN"),
        (MethodBook::BrittenViola1, "BRITTEN"),
        (MethodBook::BrittenCello1, "BRITTEN"),
        (MethodBook::BeginningStringsViola, "BEGINNING STRINGS"),
        (MethodBook::BeginningStringsCello, "BEGINNING STRINGS"),
        (MethodBook::BertaVolmer1, "BERTA VOLMER"),
        (MethodBook::ATuneADay3, "A TUNE A DAY"),
        (MethodBook::Dotzauer1, "DOTZAUER"),
        (MethodBook::Dotzauer2, "DOTZAUER"),
        (MethodBook::Pares, "PARÉS"),
        (MethodBook::Galli, "GALLI"),
        (MethodBook::AlmeidaDiasFlute, "ALMEIDA DIAS"),
        (MethodBook::AlmeidaDiasSaxophone, "ALMEIDA DIAS"),
        (MethodBook::AlmeidaDiasTrumpet, "ALMEIDA DIAS"),
        (MethodBook::AlmeidaDiasHorn, "ALMEIDA DIAS"),
        (MethodBook::AlmeidaDiasTrombone, "ALMEIDA DIAS"),
        (MethodBook::AlmeidaDiasTuba, "ALMEIDA DIAS"),
        (MethodBook::RubankOboe1, "RUBANK"),
        (MethodBook::RubankOboe2, "RUBANK"),
        (MethodBook::RubankTrumpet, "RUBANK"),
        (MethodBook::RubankElementaryHorn, "RUBANK"),
        (MethodBook::RubankIntermediateHorn, "RUBANK"),
        (MethodBook::RubankTrombone, "RUBANK"),
        (MethodBook::RubankTuba, "RUBANK"),
        (MethodBook::GiampieriOboe, "GIAMPIERI"),
        (MethodBook::GiampieriBassoon, "GIAMPIERI"),
        (MethodBook::GiampieriClarinet, "GIAMPIERI"),
        (MethodBook::GiampieriSaxophone, "GIAMPIERI"),
        (MethodBook::Weissenborn, "WEISSENBORN"),
        (MethodBook::DomingosPecci, "DOMINGOS PECCI"),
        (MethodBook::GalperClarinet1, "GALPER"),
        (MethodBook::GalperClarinet2, "GALPER"),
        (MethodBook::GalperAltoBass1, "GALPER"),
        (MethodBook::GalperAltoBass2, "GALPER"),
        (MethodBook::NaborPiresCamargo, "NABOR PIRES"),
        (MethodBook::AmadeuRussoSaxophone, "AMADEU RUSSO"),
        (MethodBook::AmadeuRussoBrass, "AMADEU RUSSO"),
        (MethodBook::Getchel2, "GETCHEL"),
    ];

    for (book, name) in names {
        assert_eq!(book.name(), name);
    }
}

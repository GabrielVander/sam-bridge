import 'package:sam_bridge/l10n/app_localizations.dart';
import 'package:sam_bridge/rust/roster/adapters/student.dart';

extension InstrumentName on AppLocalizations {
  String instrumentName(InstrumentDto instrument) => switch (instrument) {
    InstrumentDto_Violin() => instrumentViolin,
    InstrumentDto_Viola() => instrumentViola,
    InstrumentDto_Cello() => instrumentCello,
    InstrumentDto_Flute() => instrumentFlute,
    InstrumentDto_Oboe() => instrumentOboe,
    InstrumentDto_Bassoon() => instrumentBassoon,
    InstrumentDto_Clarinet() => instrumentClarinet,
    InstrumentDto_AltoClarinet() => instrumentAltoClarinet,
    InstrumentDto_BassClarinet() => instrumentBassClarinet,
    InstrumentDto_AltoSaxophone() => instrumentAltoSaxophone,
    InstrumentDto_CurvedSopranoSaxophone() => instrumentCurvedSopranoSaxophone,
    InstrumentDto_StraightSopranoSaxophone() =>
      instrumentStraightSopranoSaxophone,
    InstrumentDto_TenorSaxophone() => instrumentTenorSaxophone,
    InstrumentDto_Trumpet() => instrumentTrumpet,
    InstrumentDto_Cornet() => instrumentCornet,
    InstrumentDto_Flugelhorn() => instrumentFlugelhorn,
    InstrumentDto_FrenchHorn() => instrumentFrenchHorn,
    InstrumentDto_Trombone() => instrumentTrombone,
    InstrumentDto_Euphonium() => instrumentEuphonium,
    InstrumentDto_Tuba() => instrumentTuba,
    InstrumentDto_EnglishHorn() => instrumentEnglishHorn,
    InstrumentDto_ContraltoViolin() => instrumentContraltoViolin,
    InstrumentDto_Unknown(:final raw) => raw,
  };
}

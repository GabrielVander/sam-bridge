import 'package:sam_bridge/errors/infrastructure/error_report_mapper.dart';
import 'package:sam_bridge/errors/infrastructure/rust_call.dart';
import 'package:sam_bridge/musician_level/use_cases/ports/level.dart';
import 'package:sam_bridge/roster/use_cases/ports/instrument.dart';
import 'package:sam_bridge/roster/use_cases/ports/retrieve_students_use_case.dart';
import 'package:sam_bridge/roster/use_cases/ports/student_position.dart';
import 'package:sam_bridge/rust/api/roster.dart';

class RustRoster {
  final Future<RetrieveAllAvailableStudentsOutcomeDto> Function()
  _retrieveStudents;

  RustRoster({required this._retrieveStudents});

  Future<RetrieveStudentsOutcome> retrieveStudents() => callRust(
    () async => _outcome(await _retrieveStudents()),
    whenThrown: RetrieveStudentsFailed.new,
  );

  static RetrieveStudentsOutcome _outcome(
    RetrieveAllAvailableStudentsOutcomeDto dto,
  ) => switch (dto) {
    RetrieveAllAvailableStudentsOutcomeDto_Success(:final students) =>
      StudentsRetrieved(students.map(_student).toList()),
    RetrieveAllAvailableStudentsOutcomeDto_Failure(:final report) =>
      RetrieveStudentsFailed(ErrorReportMapper.fromDto(report)),
  };

  static StudentSummary _student(StudentSummaryDto dto) => StudentSummary(
    id: dto.id,
    name: dto.name,
    location: dto.location,
    position: _position(dto.position),
    instrument: _instrument(dto.instrument),
  );

  static StudentPosition _position(
    StudentPositionDto position,
  ) => switch (position) {
    StudentPositionDto_Candidate() => const LeveledPosition([Level.candidate]),
    StudentPositionDto_Practice() => const LeveledPosition([Level.practice]),
    StudentPositionDto_YouthService() => const LeveledPosition([
      Level.youthService,
    ]),
    StudentPositionDto_OfficialService() => const LeveledPosition([
      Level.officialService,
    ]),
    StudentPositionDto_Officialized() => const LeveledPosition([
      Level.officialized,
    ]),
    StudentPositionDto_YouthServiceHalfHour() => const LeveledPosition([
      Level.youthService,
      Level.halfHour,
    ]),
    StudentPositionDto_YouthServicePractice() => const LeveledPosition([
      Level.youthService,
      Level.practice,
    ]),
    StudentPositionDto_GemSecretary() => const GemSecretaryPosition(),
    StudentPositionDto_Invalid(:final raw) => UnrecognizedPosition(raw),
  };

  static ReportedInstrument? _instrument(
    InstrumentDto? instrument,
  ) => switch (instrument) {
    null => null,
    InstrumentDto_Violin() => const KnownInstrument(Instrument.violin),
    InstrumentDto_Viola() => const KnownInstrument(Instrument.viola),
    InstrumentDto_Cello() => const KnownInstrument(Instrument.cello),
    InstrumentDto_Flute() => const KnownInstrument(Instrument.flute),
    InstrumentDto_Oboe() => const KnownInstrument(Instrument.oboe),
    InstrumentDto_Bassoon() => const KnownInstrument(Instrument.bassoon),
    InstrumentDto_Clarinet() => const KnownInstrument(Instrument.clarinet),
    InstrumentDto_AltoClarinet() => const KnownInstrument(
      Instrument.altoClarinet,
    ),
    InstrumentDto_BassClarinet() => const KnownInstrument(
      Instrument.bassClarinet,
    ),
    InstrumentDto_AltoSaxophone() => const KnownInstrument(
      Instrument.altoSaxophone,
    ),
    InstrumentDto_CurvedSopranoSaxophone() => const KnownInstrument(
      Instrument.curvedSopranoSaxophone,
    ),
    InstrumentDto_StraightSopranoSaxophone() => const KnownInstrument(
      Instrument.straightSopranoSaxophone,
    ),
    InstrumentDto_TenorSaxophone() => const KnownInstrument(
      Instrument.tenorSaxophone,
    ),
    InstrumentDto_Trumpet() => const KnownInstrument(Instrument.trumpet),
    InstrumentDto_Cornet() => const KnownInstrument(Instrument.cornet),
    InstrumentDto_Flugelhorn() => const KnownInstrument(Instrument.flugelhorn),
    InstrumentDto_FrenchHorn() => const KnownInstrument(Instrument.frenchHorn),
    InstrumentDto_Trombone() => const KnownInstrument(Instrument.trombone),
    InstrumentDto_Euphonium() => const KnownInstrument(Instrument.euphonium),
    InstrumentDto_Tuba() => const KnownInstrument(Instrument.tuba),
    InstrumentDto_EnglishHorn() => const KnownInstrument(
      Instrument.englishHorn,
    ),
    InstrumentDto_ContraltoViolin() => const KnownInstrument(
      Instrument.contraltoViolin,
    ),
    InstrumentDto_Unknown(:final raw) => UnrecognizedInstrument(raw),
  };
}

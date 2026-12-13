import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_reason.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';
import 'package:sam_bridge/musician_level/use_cases/ports/level.dart';
import 'package:sam_bridge/roster/infrastructure/rust_roster.dart';
import 'package:sam_bridge/roster/use_cases/ports/instrument.dart';
import 'package:sam_bridge/roster/use_cases/ports/retrieve_students_use_case.dart';
import 'package:sam_bridge/roster/use_cases/ports/student_position.dart';
import 'package:sam_bridge/rust/errors/adapters/error_report.dart';
import 'package:sam_bridge/rust/api/roster.dart';

void main() {
  group('RustRoster.retrieveStudents', () {
    test('a retrieved student keeps what SAM listed', () async {
      final outcome = await rosterAnswering(
        const RetrieveAllAvailableStudentsOutcomeDto.success(
          students: [
            StudentSummaryDto(
              id: '500132',
              name: 'Jane Doe',
              position: StudentPositionDto.practice(),
              location: 'Some Location',
              instrument: InstrumentDto.violin(),
            ),
          ],
        ),
      );

      expect(
        outcome,
        const StudentsRetrieved([
          StudentSummary(
            id: '500132',
            name: 'Jane Doe',
            location: 'Some Location',
            position: LeveledPosition([Level.practice]),
            instrument: KnownInstrument(Instrument.violin),
          ),
        ]),
      );
    });

    test('every position becomes the levels it names', () async {
      final Map<StudentPositionDto, StudentPosition> positions = {
        StudentPositionDto.candidate(): LeveledPosition([Level.candidate]),
        StudentPositionDto.practice(): LeveledPosition([Level.practice]),
        StudentPositionDto.youthService(): LeveledPosition([
          Level.youthService,
        ]),
        StudentPositionDto.officialService(): LeveledPosition([
          Level.officialService,
        ]),
        StudentPositionDto.officialized(): LeveledPosition([
          Level.officialized,
        ]),
        StudentPositionDto.youthServiceHalfHour(): LeveledPosition([
          Level.youthService,
          Level.halfHour,
        ]),
        StudentPositionDto.youthServicePractice(): LeveledPosition([
          Level.youthService,
          Level.practice,
        ]),
        StudentPositionDto.gemSecretary(): GemSecretaryPosition(),
        StudentPositionDto.invalid(raw: 'ALGO DESCONHECIDO'):
            UnrecognizedPosition('ALGO DESCONHECIDO'),
      };

      for (final MapEntry(key: dto, value: position) in positions.entries) {
        final StudentSummary student = await retrievedStudent(position: dto);

        expect(student.position, position, reason: '$dto');
      }
    });

    test(
      'every instrument is recognised, keeping what SAM wrote otherwise',
      () async {
        final Map<InstrumentDto, ReportedInstrument> instruments = {
          InstrumentDto.violin(): KnownInstrument(Instrument.violin),
          InstrumentDto.viola(): KnownInstrument(Instrument.viola),
          InstrumentDto.cello(): KnownInstrument(Instrument.cello),
          InstrumentDto.flute(): KnownInstrument(Instrument.flute),
          InstrumentDto.oboe(): KnownInstrument(Instrument.oboe),
          InstrumentDto.bassoon(): KnownInstrument(Instrument.bassoon),
          InstrumentDto.clarinet(): KnownInstrument(Instrument.clarinet),
          InstrumentDto.altoClarinet(): KnownInstrument(
            Instrument.altoClarinet,
          ),
          InstrumentDto.bassClarinet(): KnownInstrument(
            Instrument.bassClarinet,
          ),
          InstrumentDto.altoSaxophone(): KnownInstrument(
            Instrument.altoSaxophone,
          ),
          InstrumentDto.curvedSopranoSaxophone(): KnownInstrument(
            Instrument.curvedSopranoSaxophone,
          ),
          InstrumentDto.straightSopranoSaxophone(): KnownInstrument(
            Instrument.straightSopranoSaxophone,
          ),
          InstrumentDto.tenorSaxophone(): KnownInstrument(
            Instrument.tenorSaxophone,
          ),
          InstrumentDto.trumpet(): KnownInstrument(Instrument.trumpet),
          InstrumentDto.cornet(): KnownInstrument(Instrument.cornet),
          InstrumentDto.flugelhorn(): KnownInstrument(Instrument.flugelhorn),
          InstrumentDto.frenchHorn(): KnownInstrument(Instrument.frenchHorn),
          InstrumentDto.trombone(): KnownInstrument(Instrument.trombone),
          InstrumentDto.euphonium(): KnownInstrument(Instrument.euphonium),
          InstrumentDto.tuba(): KnownInstrument(Instrument.tuba),
          InstrumentDto.englishHorn(): KnownInstrument(Instrument.englishHorn),
          InstrumentDto.contraltoViolin(): KnownInstrument(
            Instrument.contraltoViolin,
          ),
          InstrumentDto.unknown(raw: 'BANDOLIM'): UnrecognizedInstrument(
            'BANDOLIM',
          ),
        };

        for (final MapEntry(key: dto, value: instrument)
            in instruments.entries) {
          final StudentSummary student = await retrievedStudent(
            instrument: dto,
          );

          expect(student.instrument, instrument, reason: '$dto');
        }
      },
    );

    test('a student without an instrument has none', () async {
      final StudentSummary student = await retrievedStudent(instrument: null);

      expect(student.instrument, isNull);
    });

    test('a failure carries its reason and details', () async {
      final outcome = await rosterAnswering(
        const RetrieveAllAvailableStudentsOutcomeDto.failure(
          report: ErrorReportDto(
            kind: ErrorKindDto.sessionExpired,
            details: 'Session expired',
          ),
        ),
      );

      expect(
        outcome,
        const RetrieveStudentsFailed(
          ErrorReport(
            reason: ErrorReason.sessionExpired,
            details: 'Session expired',
          ),
        ),
      );
    });

    test('a thrown error is a generic failure naming the error', () async {
      final outcome = await RustRoster(
        retrieveStudents: () async => throw StateError('bridge down'),
      ).retrieveStudents();

      final report = (outcome as RetrieveStudentsFailed).report;
      expect(report.reason, ErrorReason.generic);
      expect(report.details, contains('bridge down'));
    });
  });
}

Future<RetrieveStudentsOutcome> rosterAnswering(
  RetrieveAllAvailableStudentsOutcomeDto dto,
) => RustRoster(retrieveStudents: () async => dto).retrieveStudents();

Future<StudentSummary> retrievedStudent({
  StudentPositionDto position = const StudentPositionDto.practice(),
  InstrumentDto? instrument,
}) async {
  final outcome = await rosterAnswering(
    RetrieveAllAvailableStudentsOutcomeDto.success(
      students: [
        StudentSummaryDto(
          id: '1',
          name: 'Jane Doe',
          position: position,
          location: 'Some Location',
          instrument: instrument,
        ),
      ],
    ),
  );

  return (outcome as StudentsRetrieved).students.single;
}

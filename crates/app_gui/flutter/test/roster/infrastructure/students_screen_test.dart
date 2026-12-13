import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_reason.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';
import 'package:sam_bridge/musician_level/use_cases/ports/level.dart';
import 'package:sam_bridge/roster/use_cases/ports/instrument.dart';
import 'package:sam_bridge/roster/use_cases/ports/retrieve_students_use_case.dart';
import 'package:sam_bridge/roster/use_cases/ports/student_position.dart';

import '../roster_screen.dart';

void main() {
  group('the row of a student', () {
    final positionNames = {
      const LeveledPosition([Level.candidate]): 'Candidato(a)',
      const LeveledPosition([Level.practice]): 'Ensaio',
      const LeveledPosition([Level.youthService]):
          'Reunião de Jovens e Menores',
      const LeveledPosition([Level.officialService]): 'Culto Oficial',
      const LeveledPosition([Level.officialized]): 'Oficialização',
      const LeveledPosition([Level.youthService, Level.halfHour]):
          'Reunião de Jovens e Menores / Meia Hora',
      const LeveledPosition([Level.youthService, Level.practice]):
          'Reunião de Jovens e Menores / Ensaio',
      const GemSecretaryPosition(): 'Secretário(a) do GEM',
      UnrecognizedPosition('ALGO DESCONHECIDO'): 'ALGO DESCONHECIDO',
    };

    for (final MapEntry(key: position, value: name) in positionNames.entries) {
      testWidgets('names the $position position "$name"', (tester) async {
        await pumpRoster(tester, [studentSummary(position: position)]);

        expect(find.text(name), findsOneWidget);
      });
    }

    const instrumentNames = {
      Instrument.violin: (portuguese: 'Violino', english: 'Violin'),
      Instrument.viola: (portuguese: 'Viola', english: 'Viola'),
      Instrument.cello: (portuguese: 'Violoncelo', english: 'Cello'),
      Instrument.flute: (portuguese: 'Flauta', english: 'Flute'),
      Instrument.oboe: (portuguese: 'Oboé', english: 'Oboe'),
      Instrument.bassoon: (portuguese: 'Fagote', english: 'Bassoon'),
      Instrument.clarinet: (portuguese: 'Clarinete', english: 'Clarinet'),
      Instrument.altoClarinet: (
        portuguese: 'Clarinete alto',
        english: 'Alto clarinet',
      ),
      Instrument.bassClarinet: (
        portuguese: 'Clarinete baixo',
        english: 'Bass clarinet',
      ),
      Instrument.altoSaxophone: (
        portuguese: 'Saxofone alto',
        english: 'Alto saxophone',
      ),
      Instrument.curvedSopranoSaxophone: (
        portuguese: 'Saxofone soprano curvo',
        english: 'Curved soprano saxophone',
      ),
      Instrument.straightSopranoSaxophone: (
        portuguese: 'Saxofone soprano reto',
        english: 'Straight soprano saxophone',
      ),
      Instrument.tenorSaxophone: (
        portuguese: 'Saxofone tenor',
        english: 'Tenor saxophone',
      ),
      Instrument.trumpet: (portuguese: 'Trompete', english: 'Trumpet'),
      Instrument.cornet: (portuguese: 'Cornet', english: 'Cornet'),
      Instrument.flugelhorn: (portuguese: 'Flugelhorn', english: 'Flugelhorn'),
      Instrument.frenchHorn: (portuguese: 'Trompa', english: 'French horn'),
      Instrument.trombone: (portuguese: 'Trombone', english: 'Trombone'),
      Instrument.euphonium: (portuguese: 'Eufônio', english: 'Euphonium'),
      Instrument.tuba: (portuguese: 'Tuba', english: 'Tuba'),
      Instrument.englishHorn: (
        portuguese: 'Corne inglês',
        english: 'English horn',
      ),
      Instrument.contraltoViolin: (
        portuguese: 'Violino contralto',
        english: 'Contralto violin',
      ),
    };

    for (final MapEntry(key: instrument, value: name)
        in instrumentNames.entries) {
      testWidgets('names the ${instrument.name} in both languages', (
        tester,
      ) async {
        final students = [
          studentSummary(instrument: KnownInstrument(instrument)),
        ];

        await pumpRoster(tester, students);
        expect(find.text(name.portuguese), findsOneWidget);

        await pumpRoster(tester, students, locale: const Locale('en'));
        expect(find.text(name.english), findsOneWidget);
      });
    }

    testWidgets('shows what SAM wrote for an unknown instrument', (
      tester,
    ) async {
      await pumpRoster(tester, [
        studentSummary(instrument: const UnrecognizedInstrument('BANDOLIM')),
      ]);

      expect(find.text('BANDOLIM'), findsOneWidget);
      expect(instrumentMark, findsOneWidget);
    });

    testWidgets('mentions no instrument when the student has none', (
      tester,
    ) async {
      await pumpRoster(tester, [studentSummary(instrument: null)]);

      expect(instrumentMark, findsNothing);
    });

    testWidgets('keeps a very long instrument name on one line', (
      tester,
    ) async {
      final longName = List.filled(40, 'INSTRUMENTO').join(' ');
      await pumpRoster(tester, [
        studentSummary(instrument: const UnrecognizedInstrument('INSTRUMENTO')),
        studentSummary(instrument: UnrecognizedInstrument(longName)),
      ]);

      expect(
        tester.getSize(find.text(longName)).height,
        tester.getSize(find.text('INSTRUMENTO')).height,
      );
    });
  });

  group('the avatar of a student', () {
    testWidgets('shows the capitalised first letter of the name', (
      tester,
    ) async {
      await pumpRoster(tester, [studentSummary(name: 'jane doe')]);

      expect(find.text('J'), findsOneWidget);
    });

    testWidgets('keeps a first character made of two code units whole', (
      tester,
    ) async {
      await pumpRoster(tester, [studentSummary(name: '𝄞 Clave')]);

      expect(find.text('𝄞'), findsOneWidget);
    });

    testWidgets('shows a question mark when the name is empty', (tester) async {
      await pumpRoster(tester, [studentSummary(name: '')]);

      expect(find.text('?'), findsOneWidget);
    });
  });

  group('opening a student', () {
    testWidgets('tapping a student opens their page, passing the name along', (
      tester,
    ) async {
      await pumpRoster(tester, [
        studentSummary(id: '500132', name: 'Jane Doe'),
      ]);

      await tester.tap(find.text('Jane Doe'));
      await tester.pumpAndSettle();

      expect(find.text('página do aluno 500132 (Jane Doe)'), findsOneWidget);
    });

    testWidgets('a student without an id cannot be opened', (tester) async {
      await pumpRoster(tester, [studentSummary(id: '', name: 'Jane Doe')]);

      await tester.tap(find.text('Jane Doe'));
      await tester.pumpAndSettle();

      expect(find.textContaining('página do aluno'), findsNothing);
      expect(opensMark, findsNothing);
    });

    testWidgets('a student with an id shows that the row can be opened', (
      tester,
    ) async {
      await pumpRoster(tester, [studentSummary(id: '1')]);

      expect(opensMark, findsOneWidget);
    });
  });

  testWidgets('loads the students again when retrying after a failure', (
    tester,
  ) async {
    await pumpStudents(
      tester,
      presenterAnswering([
        RetrieveStudentsFailed(
          ErrorReport(
            reason: ErrorReason.network,
            details: 'connection refused',
          ),
        ),
        StudentsRetrieved([studentSummary(name: 'Jane Doe')]),
      ]),
    );
    expect(find.text('Tentar novamente'), findsOneWidget);

    await tester.tap(find.text('Tentar novamente'));
    await tester.pumpAndSettle();

    expect(find.text('Tentar novamente'), findsNothing);
    expect(find.text('Jane Doe'), findsOneWidget);
  });
}

Finder get instrumentMark => find.byIcon(Icons.music_note_outlined);

Finder get opensMark => find.byIcon(Icons.chevron_right);

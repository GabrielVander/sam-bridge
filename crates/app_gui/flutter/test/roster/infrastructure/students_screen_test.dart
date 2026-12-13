import 'package:sam_bridge/errors/use_cases/ports/error_reason.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';
import 'package:sam_bridge/roster/use_cases/ports/retrieve_students_use_case.dart';
import 'package:sam_bridge/roster/use_cases/ports/student_position.dart';
import 'package:sam_bridge/roster/use_cases/ports/instrument.dart';
import 'package:sam_bridge/musician_level/use_cases/ports/level.dart';
import 'package:material_ui/material_ui.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/roster.dart';

void main() {
  group('StudentsScreen row', () {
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

    final portugueseInstrumentNames = {
      KnownInstrument(Instrument.violin): 'Violino',
      KnownInstrument(Instrument.viola): 'Viola',
      KnownInstrument(Instrument.cello): 'Violoncelo',
      KnownInstrument(Instrument.flute): 'Flauta',
      KnownInstrument(Instrument.oboe): 'Oboé',
      KnownInstrument(Instrument.bassoon): 'Fagote',
      KnownInstrument(Instrument.clarinet): 'Clarinete',
      KnownInstrument(Instrument.altoClarinet): 'Clarinete alto',
      KnownInstrument(Instrument.bassClarinet): 'Clarinete baixo',
      KnownInstrument(Instrument.altoSaxophone): 'Saxofone alto',
      KnownInstrument(Instrument.curvedSopranoSaxophone):
          'Saxofone soprano curvo',
      KnownInstrument(Instrument.straightSopranoSaxophone):
          'Saxofone soprano reto',
      KnownInstrument(Instrument.tenorSaxophone): 'Saxofone tenor',
      KnownInstrument(Instrument.trumpet): 'Trompete',
      KnownInstrument(Instrument.cornet): 'Cornet',
      KnownInstrument(Instrument.flugelhorn): 'Flugelhorn',
      KnownInstrument(Instrument.frenchHorn): 'Trompa',
      KnownInstrument(Instrument.trombone): 'Trombone',
      KnownInstrument(Instrument.euphonium): 'Eufônio',
      KnownInstrument(Instrument.tuba): 'Tuba',
      KnownInstrument(Instrument.englishHorn): 'Corne inglês',
      KnownInstrument(Instrument.contraltoViolin): 'Violino contralto',
      UnrecognizedInstrument('BANDOLIM'): 'BANDOLIM',
    };

    for (final MapEntry(key: instrument, value: name)
        in portugueseInstrumentNames.entries) {
      testWidgets('names the $instrument instrument "$name"', (tester) async {
        await pumpRoster(tester, [studentSummary(instrument: instrument)]);

        expect(find.text(name), findsOneWidget);
      });
    }

    final englishInstrumentNames = {
      KnownInstrument(Instrument.violin): 'Violin',
      KnownInstrument(Instrument.viola): 'Viola',
      KnownInstrument(Instrument.cello): 'Cello',
      KnownInstrument(Instrument.flute): 'Flute',
      KnownInstrument(Instrument.oboe): 'Oboe',
      KnownInstrument(Instrument.bassoon): 'Bassoon',
      KnownInstrument(Instrument.clarinet): 'Clarinet',
      KnownInstrument(Instrument.altoClarinet): 'Alto clarinet',
      KnownInstrument(Instrument.bassClarinet): 'Bass clarinet',
      KnownInstrument(Instrument.altoSaxophone): 'Alto saxophone',
      KnownInstrument(Instrument.curvedSopranoSaxophone):
          'Curved soprano saxophone',
      KnownInstrument(Instrument.straightSopranoSaxophone):
          'Straight soprano saxophone',
      KnownInstrument(Instrument.tenorSaxophone): 'Tenor saxophone',
      KnownInstrument(Instrument.trumpet): 'Trumpet',
      KnownInstrument(Instrument.cornet): 'Cornet',
      KnownInstrument(Instrument.flugelhorn): 'Flugelhorn',
      KnownInstrument(Instrument.frenchHorn): 'French horn',
      KnownInstrument(Instrument.trombone): 'Trombone',
      KnownInstrument(Instrument.euphonium): 'Euphonium',
      KnownInstrument(Instrument.tuba): 'Tuba',
      KnownInstrument(Instrument.englishHorn): 'English horn',
      KnownInstrument(Instrument.contraltoViolin): 'Contralto violin',
    };

    for (final MapEntry(key: instrument, value: name)
        in englishInstrumentNames.entries) {
      testWidgets('names the $instrument instrument "$name" in English', (
        tester,
      ) async {
        await pumpRoster(tester, [
          studentSummary(instrument: instrument),
        ], locale: const Locale('en'));

        expect(find.text(name), findsOneWidget);
      });
    }

    testWidgets('shows the instrument with a music note icon', (tester) async {
      await pumpRoster(tester, [
        studentSummary(instrument: KnownInstrument(Instrument.tenorSaxophone)),
      ]);

      expect(find.text('Saxofone tenor'), findsOneWidget);
      expect(find.byIcon(Icons.music_note_outlined), findsOneWidget);
    });

    testWidgets('puts the instrument between position and location', (
      tester,
    ) async {
      await pumpRoster(tester, [
        studentSummary(instrument: KnownInstrument(Instrument.oboe)),
      ]);

      final position = tester.getTopLeft(find.text('Ensaio')).dy;
      final instrument = tester.getTopLeft(find.text('Oboé')).dy;
      final location = tester.getTopLeft(find.text('Some Location')).dy;

      expect(position, lessThan(instrument));
      expect(instrument, lessThan(location));
    });

    testWidgets('shows no instrument line when there is no instrument', (
      tester,
    ) async {
      await pumpRoster(tester, [studentSummary()]);

      expect(find.byIcon(Icons.music_note_outlined), findsNothing);
      expect(find.text('Ensaio'), findsOneWidget);
      expect(find.text('Some Location'), findsOneWidget);
    });

    testWidgets('keeps a very long instrument name on one line', (
      tester,
    ) async {
      tester.view.physicalSize = const Size(360, 800);
      tester.view.devicePixelRatio = 1;
      addTearDown(tester.view.reset);
      final longName = List.filled(12, 'INSTRUMENTO').join(' ');

      await pumpRoster(tester, [
        studentSummary(instrument: UnrecognizedInstrument(longName)),
      ]);

      final text = tester.widget<Text>(find.textContaining('INSTRUMENTO'));
      expect(text.maxLines, 1);
      expect(text.overflow, TextOverflow.ellipsis);
      expect(tester.takeException(), isNull);
    });

    testWidgets('hides the decorative icon from screen readers', (
      tester,
    ) async {
      await pumpRoster(tester, [
        studentSummary(instrument: KnownInstrument(Instrument.violin)),
      ]);

      final semantics = tester.ensureSemantics();
      final glyph = String.fromCharCode(Icons.music_note_outlined.codePoint);

      expect(spokenLabels(tester), isNot(contains(contains(glyph))));
      semantics.dispose();
    });
  });

  group('StudentsScreen failure', () {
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
  });

  group('StudentsScreen navigation', () {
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
      expect(find.byIcon(Icons.chevron_right), findsNothing);
    });

    testWidgets('a student with an id shows that the row can be opened', (
      tester,
    ) async {
      await pumpRoster(tester, [studentSummary(id: '1')]);

      expect(find.byIcon(Icons.chevron_right), findsOneWidget);
    });
  });

  group('StudentsScreen avatar', () {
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
}

List<String> spokenLabels(WidgetTester tester) {
  final labels = <String>[];
  void collect(SemanticsNode node) {
    labels.add(node.label);
    node.visitChildren((child) {
      collect(child);
      return true;
    });
  }

  var root = tester.getSemantics(find.byType(MaterialApp));
  while (root.parent != null) {
    root = root.parent!;
  }
  collect(root);
  return labels;
}

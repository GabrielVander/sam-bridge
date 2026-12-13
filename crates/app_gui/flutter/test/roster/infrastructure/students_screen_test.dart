import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:sam_bridge/design_system/infrastructure/loading_indicator.dart';
import 'package:sam_bridge/rust/errors/adapters/error_report.dart';
import 'package:sam_bridge/rust/roster/adapters/roster_state.dart';
import 'package:sam_bridge/rust/roster/adapters/student.dart';

import '../roster_screen.dart';

const _failure = RosterState.failure(
  report: ErrorReportDto(
    kind: ErrorKindDto.network,
    details: 'connection refused',
  ),
);

void main() {
  group('the row of a student', () {
    final positionNames = {
      const StudentPositionDto.candidate(): 'Candidato(a)',
      const StudentPositionDto.practice(): 'Ensaio',
      const StudentPositionDto.youthService(): 'Reunião de Jovens e Menores',
      const StudentPositionDto.officialService(): 'Culto Oficial',
      const StudentPositionDto.officialized(): 'Oficialização',
      const StudentPositionDto.youthServiceHalfHour():
          'Reunião de Jovens e Menores / Meia Hora',
      const StudentPositionDto.youthServicePractice():
          'Reunião de Jovens e Menores / Ensaio',
      const StudentPositionDto.gemSecretary(): 'Secretário(a) do GEM',
      const StudentPositionDto.invalid(raw: 'ALGO DESCONHECIDO'):
          'ALGO DESCONHECIDO',
    };

    for (final MapEntry(key: position, value: name) in positionNames.entries) {
      testWidgets('names the position "$name"', (tester) async {
        await pumpRoster(tester, [
          listing([studentItem(position: position)]),
        ]);

        expect(find.text(name), findsOneWidget);
      });
    }

    final instrumentNames = {
      const InstrumentDto.violin(): (portuguese: 'Violino', english: 'Violin'),
      const InstrumentDto.viola(): (portuguese: 'Viola', english: 'Viola'),
      const InstrumentDto.cello(): (portuguese: 'Violoncelo', english: 'Cello'),
      const InstrumentDto.flute(): (portuguese: 'Flauta', english: 'Flute'),
      const InstrumentDto.oboe(): (portuguese: 'Oboé', english: 'Oboe'),
      const InstrumentDto.bassoon(): (portuguese: 'Fagote', english: 'Bassoon'),
      const InstrumentDto.clarinet(): (
        portuguese: 'Clarinete',
        english: 'Clarinet',
      ),
      const InstrumentDto.altoClarinet(): (
        portuguese: 'Clarinete alto',
        english: 'Alto clarinet',
      ),
      const InstrumentDto.bassClarinet(): (
        portuguese: 'Clarinete baixo',
        english: 'Bass clarinet',
      ),
      const InstrumentDto.altoSaxophone(): (
        portuguese: 'Saxofone alto',
        english: 'Alto saxophone',
      ),
      const InstrumentDto.curvedSopranoSaxophone(): (
        portuguese: 'Saxofone soprano curvo',
        english: 'Curved soprano saxophone',
      ),
      const InstrumentDto.straightSopranoSaxophone(): (
        portuguese: 'Saxofone soprano reto',
        english: 'Straight soprano saxophone',
      ),
      const InstrumentDto.tenorSaxophone(): (
        portuguese: 'Saxofone tenor',
        english: 'Tenor saxophone',
      ),
      const InstrumentDto.trumpet(): (
        portuguese: 'Trompete',
        english: 'Trumpet',
      ),
      const InstrumentDto.cornet(): (portuguese: 'Cornet', english: 'Cornet'),
      const InstrumentDto.flugelhorn(): (
        portuguese: 'Flugelhorn',
        english: 'Flugelhorn',
      ),
      const InstrumentDto.frenchHorn(): (
        portuguese: 'Trompa',
        english: 'French horn',
      ),
      const InstrumentDto.trombone(): (
        portuguese: 'Trombone',
        english: 'Trombone',
      ),
      const InstrumentDto.euphonium(): (
        portuguese: 'Eufônio',
        english: 'Euphonium',
      ),
      const InstrumentDto.tuba(): (portuguese: 'Tuba', english: 'Tuba'),
      const InstrumentDto.englishHorn(): (
        portuguese: 'Corne inglês',
        english: 'English horn',
      ),
      const InstrumentDto.contraltoViolin(): (
        portuguese: 'Violino contralto',
        english: 'Contralto violin',
      ),
    };

    for (final MapEntry(key: instrument, value: name)
        in instrumentNames.entries) {
      testWidgets('names the ${name.english} in both languages', (
        tester,
      ) async {
        final students = [studentItem(instrument: instrument)];

        await pumpRoster(tester, [listing(students)]);
        expect(find.text(name.portuguese), findsOneWidget);

        await pumpRoster(tester, [
          listing(students),
        ], locale: const Locale('en'));
        expect(find.text(name.english), findsOneWidget);
      });
    }

    testWidgets('shows what SAM wrote for an unknown instrument', (
      tester,
    ) async {
      await pumpRoster(tester, [
        listing([
          studentItem(instrument: const InstrumentDto.unknown(raw: 'BANDOLIM')),
        ]),
      ]);

      expect(find.text('BANDOLIM'), findsOneWidget);
      expect(instrumentMark, findsOneWidget);
    });

    testWidgets('mentions no instrument when the student has none', (
      tester,
    ) async {
      await pumpRoster(tester, [
        listing([studentItem(instrument: null)]),
      ]);

      expect(instrumentMark, findsNothing);
    });

    testWidgets('keeps a very long instrument name on one line', (
      tester,
    ) async {
      final longName = List.filled(40, 'INSTRUMENTO').join(' ');
      await pumpRoster(tester, [
        listing([
          studentItem(
            instrument: const InstrumentDto.unknown(raw: 'INSTRUMENTO'),
          ),
          studentItem(instrument: InstrumentDto.unknown(raw: longName)),
        ]),
      ]);

      expect(
        tester.getSize(find.text(longName)).height,
        tester.getSize(find.text('INSTRUMENTO')).height,
      );
    });
  });

  testWidgets('the avatar of a student shows their initial', (tester) async {
    await pumpRoster(tester, [
      listing([studentItem(name: 'Jane Doe', initial: 'J')]),
    ]);

    expect(find.text('J'), findsOneWidget);
  });

  group('opening a student', () {
    testWidgets('tapping a student opens their page, passing the name along', (
      tester,
    ) async {
      await pumpRoster(tester, [
        listing([studentItem(id: '500132', name: 'Jane Doe')]),
      ]);

      await tester.tap(find.text('Jane Doe'));
      await tester.pumpAndSettle();

      expect(find.text('página do aluno 500132 (Jane Doe)'), findsOneWidget);
    });

    testWidgets('a student who cannot be opened has no page to go to', (
      tester,
    ) async {
      await pumpRoster(tester, [
        listing([studentItem(name: 'Jane Doe', canOpen: false)]),
      ]);

      await tester.tap(find.text('Jane Doe'));
      await tester.pumpAndSettle();

      expect(find.textContaining('página do aluno'), findsNothing);
      expect(opensMark, findsNothing);
    });

    testWidgets('a student who can be opened shows it', (tester) async {
      await pumpRoster(tester, [
        listing([studentItem(canOpen: true)]),
      ]);

      expect(opensMark, findsOneWidget);
    });
  });

  testWidgets('says when there are no students', (tester) async {
    await pumpRoster(tester, [
      loaded(listing: const RosterListingDto.noStudents()),
    ]);

    expect(find.text('Nenhum aluno disponível.'), findsOneWidget);
  });

  testWidgets('shows that the students are loading', (tester) async {
    await pumpRoster(tester, [_failure, const RosterState.loading()]);

    await tester.tap(find.text('Tentar novamente'));
    await tester.pump();
    await tester.pump();

    expect(find.byType(LoadingIndicator), findsOneWidget);
  });

  testWidgets('loads the students again when retrying after a failure', (
    tester,
  ) async {
    await pumpRoster(tester, [
      _failure,
      listing([studentItem(name: 'Jane Doe')]),
    ]);
    expect(find.text('Tentar novamente'), findsOneWidget);

    await tester.tap(find.text('Tentar novamente'));
    await tester.pumpAndSettle();

    expect(find.text('Tentar novamente'), findsNothing);
    expect(find.text('Jane Doe'), findsOneWidget);
  });
}

Finder get instrumentMark => find.byIcon(Icons.music_note_outlined);

Finder get opensMark => find.byIcon(Icons.chevron_right);

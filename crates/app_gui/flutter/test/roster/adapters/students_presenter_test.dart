import 'dart:async';

import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_reason.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';
import 'package:sam_bridge/roster/adapters/students_presenter.dart';
import 'package:sam_bridge/roster/use_cases/ports/retrieve_students_use_case.dart';

import '../roster_screen.dart';

final _ana = studentSummary(name: 'Ana', location: 'Centro');
final _beto = studentSummary(name: 'Beto', location: 'Jardim');
final _anaFromJardim = studentSummary(name: 'Ana Lima', location: 'Jardim');

void main() {
  group('loading the students', () {
    test('waits until the roster is opened', () {
      final presenter = presenterAnswering([]);

      expect(presenter.stateValue, isA<StudentsIdle>());
    });

    test('is in progress until SAM answers', () async {
      final answer = Completer<RetrieveStudentsOutcome>();
      final presenter = StudentsPresenter(
        retrieveStudents: () => answer.future,
      );

      final opening = presenter.open();
      expect(presenter.stateValue, isA<StudentsLoading>());

      answer.complete(StudentsRetrieved([_ana, _beto]));
      await opening;
      expect(listedNames(presenter), ['Ana', 'Beto']);
    });

    test('happens only the first time the roster is opened', () async {
      final presenter = presenterAnswering([
        StudentsRetrieved([_ana]),
        StudentsRetrieved([_beto]),
      ]);

      await presenter.open();
      await presenter.open();

      expect(listedNames(presenter), ['Ana']);
    });

    test('says why when it fails', () async {
      const report = ErrorReport(
        reason: ErrorReason.unexpectedResponse,
        details: 'missing table',
      );
      final presenter = presenterAnswering([
        const RetrieveStudentsFailed(report),
      ]);

      await presenter.open();

      expect(
        presenter.stateValue,
        isA<StudentsFailure>().having((state) => state.report, 'why', report),
      );
    });

    test('may find no students at all', () async {
      final presenter = await openedWith([]);

      expect(loaded(presenter).listing, isA<NoStudents>());
    });
  });

  group('searching by name', () {
    test('ignores accents, case and surrounding spaces', () async {
      final presenter = await openedWith(named(['João Silva', 'Maria Souza']));

      presenter.filter(nameQuery: '  JOAO ');

      expect(listedNames(presenter), ['João Silva']);
    });

    test('tolerates small typos', () async {
      final presenter = await openedWith(named(['João Silva', 'Maria Souza']));

      presenter.filter(nameQuery: 'mria');

      expect(listedNames(presenter), contains('Maria Souza'));
    });

    test('finds a word far into a long name', () async {
      const longName =
          'Maria Aparecida da Conceição dos Santos Oliveira Pereira';
      final presenter = await openedWith(named([longName, 'Pedro Santos']));

      presenter.filter(nameQuery: 'pereira');

      expect(listedNames(presenter), [longName]);
    });

    test('can be cleared only while there is a search', () async {
      final presenter = await openedWith([_ana]);
      expect(loaded(presenter).canClearSearch, isFalse);

      presenter.filter(nameQuery: 'Ana');
      expect(loaded(presenter).canClearSearch, isTrue);

      presenter.clearSearch();
      expect(loaded(presenter).canClearSearch, isFalse);
    });

    // testWidgets only for their fake clock: no widget is involved.
    testWidgets('waits for a pause in typing', (tester) async {
      final presenter = await openedWith([_ana, _beto]);

      presenter.search('b');
      await tester.pump(const Duration(milliseconds: 249));
      presenter.search('beto');
      await tester.pump(const Duration(milliseconds: 249));
      expect(listedNames(presenter), ['Ana', 'Beto']);

      await tester.pump(const Duration(milliseconds: 1));
      expect(listedNames(presenter), ['Beto']);
    });

    testWidgets('is dropped when cleared before it applies', (tester) async {
      final presenter = await openedWith([_ana, _beto]);

      presenter.search('beto');
      presenter.clearSearch();
      await tester.pump(const Duration(seconds: 1));

      expect(listedNames(presenter), ['Ana', 'Beto']);
    });

    testWidgets('is dropped when the presenter closes before it applies', (
      tester,
    ) async {
      final presenter = await openedWith([_ana]);

      presenter.search('beto');
      await presenter.close();

      // A search still waiting here would fail the test when it ends.
    });
  });

  group('filtering by location', () {
    test('offers each named location once, in alphabetical order', () async {
      final presenter = await openedWith([
        for (final location in ['Vila Nova', 'Centro', 'Jardim', 'Centro', ''])
          studentSummary(location: location),
      ]);

      expect(loaded(presenter).availableLocations, [
        'Centro',
        'Jardim',
        'Vila Nova',
      ]);
    });

    test('lists only the students of the chosen locations', () async {
      final presenter = await openedWith([_ana, _beto]);

      presenter.filter(selectedLocations: {'Jardim'});

      expect(listedNames(presenter), ['Beto']);
    });

    test('keeps the name being searched', () async {
      final presenter = await openedWith([_ana, _beto, _anaFromJardim]);

      presenter.filter(nameQuery: 'ana');
      presenter.filter(selectedLocations: {'Jardim'});

      expect(presenter.nameQuery, 'ana');
      expect(listedNames(presenter), ['Ana Lima']);
    });

    test('removing a location keeps the other chosen ones', () async {
      final presenter = await openedWith([_ana, _beto]);
      presenter.filter(selectedLocations: {'Centro', 'Jardim'});

      presenter.removeLocation('Centro');

      expect(loaded(presenter).selectedLocations, {'Jardim'});
      expect(listedNames(presenter), ['Beto']);
    });

    test('is summarised by how many locations are chosen', () async {
      final presenter = await openedWith([_ana, _beto]);
      expect(loaded(presenter).locationFilter, isA<AnyLocation>());
      expect(loaded(presenter).showsSelectedLocations, isFalse);

      presenter.filter(selectedLocations: {'Centro', 'Jardim'});

      expect(
        loaded(presenter).locationFilter,
        isA<ChosenLocations>().having((chosen) => chosen.count, 'count', 2),
      );
      expect(loaded(presenter).showsSelectedLocations, isTrue);
    });
  });

  group('when nobody matches', () {
    test('names the search and the chosen locations', () async {
      final presenter = await openedWith([_ana]);

      presenter.filter(nameQuery: 'zzzz', selectedLocations: {'Centro'});

      final nobody = loaded(presenter).listing as NoMatches;
      expect(nobody.searchedName, 'zzzz');
      expect(nobody.chosenLocations, ['Centro']);
    });

    test('leaves out the filters that are not set', () async {
      final presenter = await openedWith([_ana]);

      presenter.filter(nameQuery: 'zzzz');
      expect((loaded(presenter).listing as NoMatches).chosenLocations, isNull);

      presenter.filter(nameQuery: '', selectedLocations: {'Jardim'});
      expect((loaded(presenter).listing as NoMatches).searchedName, isNull);
    });
  });

  group('clearing the filters', () {
    test('is possible while a name or a location is set', () async {
      final presenter = await openedWith([_ana]);
      expect(loaded(presenter).isFiltering, isFalse);

      presenter.filter(nameQuery: 'Ana');
      expect(loaded(presenter).isFiltering, isTrue);

      presenter.filter(nameQuery: '', selectedLocations: {'Centro'});
      expect(loaded(presenter).isFiltering, isTrue);
    });

    test('lists everyone again', () async {
      final presenter = await openedWith([_ana, _beto]);
      presenter.filter(nameQuery: 'ana', selectedLocations: {'Centro'});

      presenter.clearFilters();

      expect(loaded(presenter).nameQuery, '');
      expect(loaded(presenter).selectedLocations, isEmpty);
      expect(listedNames(presenter), ['Ana', 'Beto']);
    });
  });

  group('remembering the chosen locations', () {
    test('starts with the ones remembered from before', () async {
      final presenter = await openedWith(
        [_ana, _beto],
        rememberedLocations: {'Jardim'},
      );

      expect(loaded(presenter).selectedLocations, {'Jardim'});
      expect(listedNames(presenter), ['Beto']);
    });

    test('follows every change to them', () async {
      final remembered = <Set<String>>[];
      final presenter = await openedWith([_ana, _beto], remembered: remembered);

      presenter.filter(selectedLocations: {'Centro', 'Jardim'});
      presenter.removeLocation('Centro');
      presenter.clearFilters();

      expect(remembered, [
        {'Centro', 'Jardim'},
        {'Jardim'},
        <String>{},
      ]);
    });

    test('ignores searches by name', () async {
      final remembered = <Set<String>>[];
      final presenter = await openedWith([_ana], remembered: remembered);

      presenter.filter(nameQuery: 'Ana');

      expect(remembered, isEmpty);
    });
  });
}

/// Each choice of locations the presenter asks to remember joins [remembered].
Future<StudentsPresenter> openedWith(
  List<StudentSummary> students, {
  Set<String> rememberedLocations = const {},
  List<Set<String>>? remembered,
}) async {
  final presenter = StudentsPresenter(
    retrieveStudents: () async => StudentsRetrieved(students),
    rememberedLocations: rememberedLocations,
    rememberLocations: (locations) async => remembered?.add(locations),
  );
  await presenter.open();
  return presenter;
}

List<StudentSummary> named(List<String> names) => [
  for (final name in names) studentSummary(name: name),
];

List<String> listedNames(StudentsPresenter presenter) => [
  for (final student in (loaded(presenter).listing as Matches).students)
    student.name,
];

StudentsLoaded loaded(StudentsPresenter presenter) =>
    presenter.stateValue as StudentsLoaded;

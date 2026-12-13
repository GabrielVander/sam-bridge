import 'package:sam_bridge/roster/use_cases/ports/retrieve_students_use_case.dart';
import 'package:sam_bridge/roster/use_cases/ports/student_position.dart';
import 'package:sam_bridge/musician_level/use_cases/ports/level.dart';

import 'dart:async';

import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_reason.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';
import 'package:sam_bridge/roster/adapters/students_presenter.dart';

import '../../support/roster.dart';

void main() {
  group('StudentsPresenter', () {
    test('starts idle', () {
      final cubit = StudentsPresenter(
        retrieveStudents: () async => StudentsRetrieved([]),
      );

      expect(cubit.stateValue, isA<StudentsIdle>());
    });

    test('load() transitions Idle -> Loading -> Loaded on success', () async {
      final roster = Completer<RetrieveStudentsOutcome>();
      final cubit = StudentsPresenter(retrieveStudents: () => roster.future);

      final loadFuture = cubit.load();
      expect(cubit.stateValue, isA<StudentsLoading>());

      roster.complete(
        StudentsRetrieved([
          studentSummary(
            id: '1',
            name: 'Ana',
            position: const LeveledPosition([Level.candidate]),
            location: 'Loc A',
          ),
          studentSummary(
            id: '2',
            name: 'Beto',
            position: const LeveledPosition([Level.youthService]),
            location: 'Loc B',
          ),
        ]),
      );
      await loadFuture;

      expect(listedIds(cubit), ['1', '2']);
    });

    test('opening the roster loads it the first time', () async {
      final cubit = presenterAnswering([
        StudentsRetrieved([studentSummary(id: '1')]),
      ]);

      await cubit.open();

      expect(listedIds(cubit), ['1']);
    });

    test('opening the roster again keeps what is already loaded', () async {
      final cubit = presenterAnswering([
        StudentsRetrieved([studentSummary(id: '1')]),
      ]);
      await cubit.open();

      await cubit.open();

      expect(listedIds(cubit), ['1']);
    });

    test(
      'load() transitions Loading -> Failure carrying the mapped error report',
      () async {
        final cubit = StudentsPresenter(
          retrieveStudents: () async => RetrieveStudentsFailed(
            ErrorReport(
              reason: ErrorReason.unexpectedResponse,
              details: 'missing table',
            ),
          ),
        );

        await cubit.load();

        final state = cubit.stateValue;
        expect(state, isA<StudentsFailure>());
        expect(
          (state as StudentsFailure).report,
          const ErrorReport(
            reason: ErrorReason.unexpectedResponse,
            details: 'missing table',
          ),
        );
      },
    );

    test('an empty roster has no students to list', () async {
      final cubit = presenterAnswering([StudentsRetrieved([])]);

      await cubit.load();

      expect((cubit.stateValue as StudentsLoaded).listing, isA<NoStudents>());
    });

    test('filters that match nobody leave no matches to list', () async {
      final cubit = presenterAnswering([
        StudentsRetrieved([studentSummary(name: 'Ana')]),
      ]);

      await cubit.load();
      cubit.filter(nameQuery: 'zzzz');

      expect((cubit.stateValue as StudentsLoaded).listing, isA<NoMatches>());
    });

    test('lists the students that match the filters', () async {
      final cubit = presenterAnswering([
        StudentsRetrieved([
          studentSummary(id: '1', name: 'Ana'),
          studentSummary(id: '2', name: 'Beto'),
        ]),
      ]);

      await cubit.load();
      cubit.filter(nameQuery: 'Beto');

      expect(listedIds(cubit), ['2']);
    });

    test('is filtering only while a name or a location is set', () async {
      final cubit = presenterAnswering([
        StudentsRetrieved([studentSummary(location: 'Loc A')]),
      ]);
      bool isFiltering() => (cubit.stateValue as StudentsLoaded).isFiltering;

      await cubit.load();
      expect(isFiltering(), isFalse);

      cubit.filter(nameQuery: 'Ana');
      expect(isFiltering(), isTrue);

      cubit.filter(nameQuery: '', selectedLocations: {'Loc A'});
      expect(isFiltering(), isTrue);
    });

    test('can clear the search only while a name is searched', () async {
      final cubit = presenterAnswering([
        StudentsRetrieved([studentSummary()]),
      ]);
      bool canClearSearch() =>
          (cubit.stateValue as StudentsLoaded).canClearSearch;

      await cubit.load();
      expect(canClearSearch(), isFalse);

      cubit.filter(nameQuery: 'Ana');
      expect(canClearSearch(), isTrue);
    });

    test('summarises the location filter by how many are chosen', () async {
      final cubit = presenterAnswering([
        StudentsRetrieved([
          studentSummary(id: '1', location: 'Loc A'),
          studentSummary(id: '2', location: 'Loc B'),
        ]),
      ]);
      LocationFilterSummary summary() =>
          (cubit.stateValue as StudentsLoaded).locationFilter;

      await cubit.load();
      expect(summary(), isA<AnyLocation>());

      cubit.filter(selectedLocations: {'Loc A', 'Loc B'});
      expect(
        summary(),
        isA<ChosenLocations>().having((chosen) => chosen.count, 'count', 2),
      );
    });

    test('shows the chosen locations only while there are some', () async {
      final cubit = presenterAnswering([
        StudentsRetrieved([studentSummary(location: 'Loc A')]),
      ]);
      bool shows() =>
          (cubit.stateValue as StudentsLoaded).showsSelectedLocations;

      await cubit.load();
      expect(shows(), isFalse);

      cubit.filter(selectedLocations: {'Loc A'});
      expect(shows(), isTrue);
    });

    test('no matches name the search and the chosen locations', () async {
      final cubit = presenterAnswering([
        StudentsRetrieved([studentSummary(name: 'Ana', location: 'Loc A')]),
      ]);

      await cubit.load();
      cubit.filter(nameQuery: 'zzzz', selectedLocations: {'Loc A'});

      final listing = (cubit.stateValue as StudentsLoaded).listing as NoMatches;
      expect(listing.searchedName, 'zzzz');
      expect(listing.chosenLocations, ['Loc A']);
    });

    test('filter() narrows students by selected locations', () async {
      final cubit = StudentsPresenter(
        retrieveStudents: () async => StudentsRetrieved([
          studentSummary(
            id: '1',
            name: 'Ana',
            position: const LeveledPosition([Level.candidate]),
            location: 'Loc A',
          ),
          studentSummary(
            id: '2',
            name: 'Beto',
            position: const LeveledPosition([Level.candidate]),
            location: 'Loc B',
          ),
        ]),
      );

      await cubit.load();
      cubit.filter(selectedLocations: {'Loc B'});

      expect(listedIds(cubit), ['2']);
    });

    test('finds names ignoring accents, case and surrounding spaces', () async {
      final cubit = await _loadedWith(['João Silva', 'Maria Souza']);

      cubit.filter(nameQuery: '  JOAO ');

      expect(listedIds(cubit), ['João Silva']);
    });

    test('tolerates small typos in the name', () async {
      final cubit = await _loadedWith(['João Silva', 'Maria Souza']);

      cubit.filter(nameQuery: 'mria');

      expect(listedIds(cubit), contains('Maria Souza'));
    });

    test('finds a word far into a long name', () async {
      const longName =
          'Maria Aparecida da Conceição dos Santos Oliveira Pereira';
      final cubit = await _loadedWith([longName, 'Pedro Santos']);

      cubit.filter(nameQuery: 'pereira');

      expect(listedIds(cubit), [longName]);
    });

    test('combines the name and the locations', () async {
      final cubit = presenterAnswering([
        StudentsRetrieved([
          studentSummary(id: '1', name: 'Maria', location: 'Centro'),
          studentSummary(id: '2', name: 'Pedro', location: 'Jardim'),
          studentSummary(id: '3', name: 'Maria', location: 'Jardim'),
        ]),
      ]);
      await cubit.load();

      cubit.filter(nameQuery: 'maria', selectedLocations: {'Jardim'});

      expect(listedIds(cubit), ['3']);
    });

    test('choosing locations keeps the name being searched', () async {
      final cubit = presenterAnswering([
        StudentsRetrieved([
          studentSummary(id: '1', name: 'Maria', location: 'Centro'),
          studentSummary(id: '2', name: 'Pedro', location: 'Centro'),
        ]),
      ]);
      await cubit.load();
      cubit.filter(nameQuery: 'maria');

      cubit.filter(selectedLocations: {'Centro'});

      expect(cubit.nameQuery, 'maria');
      expect(listedIds(cubit), ['1']);
    });

    test('offers each named location once, in alphabetical order', () async {
      final cubit = presenterAnswering([
        StudentsRetrieved([
          studentSummary(id: '1', location: 'Vila Nova'),
          studentSummary(id: '2', location: 'Centro'),
          studentSummary(id: '3', location: 'Jardim'),
          studentSummary(id: '4', location: 'Centro'),
          studentSummary(id: '5', location: ''),
        ]),
      ]);

      await cubit.load();

      expect((cubit.stateValue as StudentsLoaded).availableLocations, [
        'Centro',
        'Jardim',
        'Vila Nova',
      ]);
    });

    // testWidgets only for its fake clock: no widget is involved.
    testWidgets('closing drops a search still waiting to apply', (
      tester,
    ) async {
      final cubit = presenterAnswering([
        StudentsRetrieved([studentSummary()]),
      ]);
      await cubit.load();

      cubit.search('Ana');
      await cubit.close();
      await tester.pump(const Duration(seconds: 1));
    });

    test('remembers the name being searched', () async {
      final cubit = presenterAnswering([StudentsRetrieved([])]);
      expect(cubit.nameQuery, '');

      await cubit.load();
      cubit.filter(nameQuery: 'Ana');

      expect(cubit.nameQuery, 'Ana');
    });

    test('removing a location keeps the other selected ones', () async {
      final cubit = presenterAnswering([
        StudentsRetrieved([
          studentSummary(id: '1', location: 'Loc A'),
          studentSummary(id: '2', location: 'Loc B'),
        ]),
      ]);

      await cubit.load();
      cubit.filter(selectedLocations: {'Loc A', 'Loc B'});
      cubit.removeLocation('Loc A');

      expect((cubit.stateValue as StudentsLoaded).selectedLocations, {'Loc B'});
      expect(listedIds(cubit), ['2']);
    });

    test('filters by the locations remembered from before', () async {
      final cubit = StudentsPresenter(
        retrieveStudents: () async => StudentsRetrieved([
          studentSummary(id: '1', location: 'Loc A'),
          studentSummary(id: '2', location: 'Loc B'),
        ]),
        rememberedLocations: {'Loc B'},
      );

      await cubit.load();

      expect((cubit.stateValue as StudentsLoaded).selectedLocations, {'Loc B'});
      expect(listedIds(cubit), ['2']);
    });

    test('remembers the chosen locations', () async {
      final List<Set<String>> remembered = [];
      final cubit = StudentsPresenter(
        retrieveStudents: () async =>
            StudentsRetrieved([studentSummary(location: 'Loc A')]),
        rememberLocations: (locations) async => remembered.add(locations),
      );

      await cubit.load();
      cubit.filter(selectedLocations: {'Loc A'});

      expect(remembered, [
        {'Loc A'},
      ]);
    });

    test('removing a location remembers the other chosen ones', () async {
      final List<Set<String>> remembered = [];
      final cubit = StudentsPresenter(
        retrieveStudents: () async => StudentsRetrieved([
          studentSummary(id: '1', location: 'Loc A'),
          studentSummary(id: '2', location: 'Loc B'),
        ]),
        rememberedLocations: {'Loc A', 'Loc B'},
        rememberLocations: (locations) async => remembered.add(locations),
      );

      await cubit.load();
      cubit.removeLocation('Loc A');

      expect(remembered, [
        {'Loc B'},
      ]);
    });

    test('searching a name leaves the remembered locations alone', () async {
      final List<Set<String>> remembered = [];
      final cubit = StudentsPresenter(
        retrieveStudents: () async => StudentsRetrieved([studentSummary()]),
        rememberLocations: (locations) async => remembered.add(locations),
      );

      await cubit.load();
      cubit.filter(nameQuery: 'Ana');

      expect(remembered, isEmpty);
    });

    test('clearing the filters forgets the chosen locations', () async {
      final List<Set<String>> remembered = [];
      final cubit = StudentsPresenter(
        retrieveStudents: () async =>
            StudentsRetrieved([studentSummary(location: 'Loc A')]),
        rememberedLocations: {'Loc A'},
        rememberLocations: (locations) async => remembered.add(locations),
      );

      await cubit.load();
      cubit.clearFilters();

      expect(remembered, [<String>{}]);
    });

    test('clearFilters() resets query and locations', () async {
      final cubit = StudentsPresenter(
        retrieveStudents: () async => StudentsRetrieved([
          studentSummary(
            id: '1',
            name: 'Ana',
            position: const LeveledPosition([Level.candidate]),
            location: 'Loc A',
          ),
        ]),
      );

      await cubit.load();
      cubit.filter(nameQuery: 'nobody-matches-this');
      cubit.clearFilters();

      final loaded = cubit.stateValue as StudentsLoaded;
      expect(loaded.nameQuery, '');
      expect(loaded.selectedLocations, isEmpty);
      expect(listedIds(cubit), ['1']);
    });
  });
}

List<String> listedIds(StudentsPresenter presenter) =>
    switch ((presenter.stateValue as StudentsLoaded).listing) {
      Matches(:final students) => students.map((s) => s.id).toList(),
      _ => [],
    };

Future<StudentsPresenter> _loadedWith(List<String> names) async {
  final cubit = presenterAnswering([
    StudentsRetrieved([
      for (final name in names) studentSummary(id: name, name: name),
    ]),
  ]);
  await cubit.load();
  return cubit;
}

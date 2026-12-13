import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:sam_bridge/rust/roster/adapters/roster_state.dart';

import '../fake_roster_bridge.dart';
import '../roster_screen.dart';

final _everyone = loaded(
  listing: RosterListingDto.matches(students: [studentItem()]),
  availableLocations: ['Alfa', 'Beta'],
);

void main() {
  group('searching by name', () {
    testWidgets('searches for every change as it is typed', (tester) async {
      final roster = await pumpRoster(tester, [_everyone]);

      await tester.enterText(_searchField, 'b');
      await tester.enterText(_searchField, 'br');

      expect(roster.filters, const [Searched('b'), Searched('br')]);
    });

    testWidgets('offers no clear button without a search', (tester) async {
      await pumpRoster(tester, [_everyone]);

      expect(_clearSearch, findsNothing);
    });

    testWidgets('the clear button empties the field and clears the search', (
      tester,
    ) async {
      final roster = await pumpRoster(tester, [
        loaded(canClearSearch: true),
      ], searchedName: 'bruno');

      await tester.tap(_clearSearch);
      await tester.pumpAndSettle();

      expect(searchedText(tester), isEmpty);
      expect(roster.filters, const [SearchCleared()]);
    });

    testWidgets('remembers the search when the screen is shown again', (
      tester,
    ) async {
      await pumpRoster(tester, [_everyone], searchedName: 'bruno');

      expect(searchedText(tester), 'bruno');
    });
  });

  group('filtering by location', () {
    testWidgets('applying a selection chooses those locations', (tester) async {
      final roster = await pumpRoster(tester, [_everyone]);

      await pickLocations(tester, ['Alfa', 'Beta']);

      expect(roster.filters, const [
        LocationsChosen({'Alfa', 'Beta'}),
      ]);
    });

    testWidgets('without a choice the button offers to filter', (tester) async {
      await pumpRoster(tester, [_everyone]);
      expect(find.text('Filtrar por local'), findsOneWidget);

      await pumpRoster(tester, [_everyone], locale: const Locale('en'));
      expect(find.text('Filter by location'), findsOneWidget);
    });

    testWidgets('the button counts the chosen locations', (tester) async {
      final one = _choosing(['Alfa']);
      final two = _choosing(['Alfa', 'Beta']);

      await pumpRoster(tester, [one]);
      expect(find.text('1 local'), findsOneWidget);
      await pumpRoster(tester, [two]);
      expect(find.text('2 locais'), findsOneWidget);

      await pumpRoster(tester, [one], locale: const Locale('en'));
      expect(find.text('1 location'), findsOneWidget);
      await pumpRoster(tester, [two], locale: const Locale('en'));
      expect(find.text('2 locations'), findsOneWidget);
    });

    testWidgets('the picker starts from the chosen locations', (tester) async {
      final roster = await pumpRoster(tester, [
        _choosing(['Alfa']),
      ]);

      await pickLocations(tester, ['Beta']);

      expect(roster.filters, const [
        LocationsChosen({'Alfa', 'Beta'}),
      ]);
    });

    testWidgets('cancelling leaves the filter as it was', (tester) async {
      final roster = await pumpRoster(tester, [_everyone]);

      await openLocationPicker(tester);
      await tester.tap(locationOption('Alfa'));
      await tester.pumpAndSettle();
      await tester.tap(find.text('Cancelar'));
      await tester.pumpAndSettle();

      expect(_dialog, findsNothing);
      expect(roster.filters, isEmpty);
    });

    testWidgets('clearing inside the picker unticks everything', (
      tester,
    ) async {
      final roster = await pumpRoster(tester, [
        _choosing(['Alfa']),
      ]);

      await openLocationPicker(tester);
      await tester.tap(inDialog(find.text('Limpar')));
      await tester.pumpAndSettle();
      await tester.tap(find.text('Aplicar'));
      await tester.pumpAndSettle();

      expect(roster.filters, const [LocationsChosen({})]);
    });

    testWidgets('each chosen location has a chip that removes it', (
      tester,
    ) async {
      final roster = await pumpRoster(tester, [
        _choosing(['Alfa', 'Beta']),
      ]);
      expect(locationChip('Beta'), findsOneWidget);

      await tester.tap(
        find.descendant(
          of: locationChip('Alfa'),
          matching: find.byTooltip('Excluir'),
        ),
      );
      await tester.pumpAndSettle();

      expect(roster.filters, const [LocationRemoved('Alfa')]);
    });

    testWidgets('says so when there are no locations to choose from', (
      tester,
    ) async {
      await pumpRoster(tester, [loaded(availableLocations: [])]);

      await openLocationPicker(tester);

      expect(find.text('Nenhum local disponível.'), findsOneWidget);
    });
  });

  group('clearing every filter at once', () {
    testWidgets('empties the search field and clears the filters', (
      tester,
    ) async {
      final roster = await pumpRoster(tester, [
        loaded(isFiltering: true),
      ], searchedName: 'ana');

      await tester.tap(find.text('Limpar'));
      await tester.pumpAndSettle();

      expect(searchedText(tester), isEmpty);
      expect(roster.filters, const [FiltersCleared()]);
    });

    testWidgets('is not offered while nothing is filtered', (tester) async {
      await pumpRoster(tester, [_everyone]);

      expect(find.text('Limpar'), findsNothing);
    });
  });

  group('when the filters leave nothing', () {
    testWidgets('names the search and the locations', (tester) async {
      await pumpRoster(tester, [
        _nobodyMatching(searchedName: 'zzzz', chosenLocations: ['Alfa']),
      ]);

      expect(find.text('Nenhum resultado para "zzzz"'), findsOneWidget);
      expect(find.text('em Alfa'), findsOneWidget);
    });

    testWidgets('names only the search without chosen locations', (
      tester,
    ) async {
      await pumpRoster(tester, [_nobodyMatching(searchedName: 'zzzz')]);

      expect(find.text('Nenhum resultado para "zzzz"'), findsOneWidget);
      expect(find.textContaining('em '), findsNothing);
    });

    testWidgets('names only the locations without a search', (tester) async {
      await pumpRoster(tester, [
        _nobodyMatching(chosenLocations: ['Alfa', 'Beta']),
      ]);

      expect(find.text('Nenhum resultado'), findsOneWidget);
      expect(find.text('em Alfa, Beta'), findsOneWidget);
    });

    testWidgets('offers to clear the filters', (tester) async {
      final roster = await pumpRoster(tester, [
        _nobodyMatching(searchedName: 'zzzz'),
      ], searchedName: 'zzzz');

      await tester.tap(find.text('Limpar filtros'));
      await tester.pumpAndSettle();

      expect(searchedText(tester), isEmpty);
      expect(roster.filters, const [FiltersCleared()]);
    });
  });
}

RosterState _choosing(List<String> locations) => loaded(
  availableLocations: ['Alfa', 'Beta'],
  locationFilter: LocationFilterDto.chosen(locations: locations),
);

RosterState _nobodyMatching({
  String? searchedName,
  List<String>? chosenLocations,
}) => loaded(
  listing: RosterListingDto.noMatches(
    searchedName: searchedName,
    chosenLocations: chosenLocations,
  ),
);

String? searchedText(WidgetTester tester) =>
    tester.widget<TextField>(_searchField).controller?.text;

Finder get _clearSearch => find.byTooltip('Limpar busca');

Finder get _searchField => find.widgetWithText(TextField, 'Buscar por nome…');

Future<void> openLocationPicker(WidgetTester tester) async {
  await tester.tap(find.byIcon(Icons.filter_list));
  await tester.pumpAndSettle();
}

Finder inDialog(Finder finder) =>
    find.descendant(of: _dialog, matching: finder);

Finder get _dialog => find.widgetWithText(AlertDialog, 'Aplicar');

Future<void> pickLocations(WidgetTester tester, List<String> locations) async {
  await openLocationPicker(tester);
  for (final location in locations) {
    await tester.tap(locationOption(location));
    await tester.pumpAndSettle();
  }
  await tester.tap(find.text('Aplicar'));
  await tester.pumpAndSettle();
}

Finder locationOption(String location) =>
    find.widgetWithText(CheckboxListTile, location);

Finder locationChip(String location) =>
    find.widgetWithText(InputChip, location);

import 'package:bloc_signals_flutter/bloc_signals_flutter.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';
import 'package:sam_bridge/roster/infrastructure/roster_presenter.dart';
import 'package:sam_bridge/roster/infrastructure/students_screen.dart';
import 'package:sam_bridge/rust/roster/adapters/roster_state.dart';
import 'package:sam_bridge/rust/roster/adapters/student.dart';

import '../l10n/localized_app.dart';
import 'fake_roster_bridge.dart';

StudentItemDto studentItem({
  String id = '1',
  String name = 'Jane Doe',
  String initial = 'J',
  String location = 'Some Location',
  StudentPositionDto position = const StudentPositionDto.practice(),
  InstrumentDto? instrument,
  bool canOpen = true,
}) => StudentItemDto(
  id: id,
  name: name,
  initial: initial,
  location: location,
  position: position,
  instrument: instrument,
  canOpen: canOpen,
);

RosterState listing(List<StudentItemDto> students) =>
    loaded(listing: RosterListingDto.matches(students: students));

RosterState loaded({
  RosterListingDto listing = const RosterListingDto.noStudents(),
  List<String> availableLocations = const [],
  LocationFilterDto locationFilter = const LocationFilterDto.any(),
  bool canClearSearch = false,
  bool isFiltering = false,
}) => RosterState.loaded(
  listing: listing,
  availableLocations: availableLocations,
  locationFilter: locationFilter,
  canClearSearch: canClearSearch,
  isFiltering: isFiltering,
);

/// Rust answers each load of the roster with the next of [states].
Future<FakeRosterBridge> pumpRoster(
  WidgetTester tester,
  List<RosterState> states, {
  String searchedName = '',
  Locale locale = portuguese,
}) async {
  final roster = FakeRosterBridge(states, searchedName: searchedName);
  final router = GoRouter(
    initialLocation: '/students',
    routes: [
      GoRoute(
        path: '/students',
        builder: (_, _) => const Scaffold(body: StudentsScreen()),
        routes: [
          GoRoute(
            path: ':studentId',
            builder: (_, state) => Scaffold(
              body: Text(
                'página do aluno ${state.pathParameters['studentId']} '
                '(${state.extra})',
              ),
            ),
          ),
        ],
      ),
    ],
  );

  await tester.pumpWidget(
    BlocSignalProvider<RosterPresenter>.value(
      value: rosterPresenterOver(roster),
      child: localizedRouterApp(router, locale: locale),
    ),
  );
  await tester.pumpAndSettle();
  return roster;
}

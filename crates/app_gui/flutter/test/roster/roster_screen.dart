import 'package:bloc_signals_flutter/bloc_signals_flutter.dart';
import 'package:material_ui/material_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:sam_bridge/roster/adapters/students_presenter.dart';
import 'package:sam_bridge/roster/infrastructure/students_screen.dart';
import 'package:sam_bridge/musician_level/use_cases/ports/level.dart';
import 'package:sam_bridge/roster/use_cases/ports/instrument.dart';
import 'package:sam_bridge/roster/use_cases/ports/retrieve_students_use_case.dart';
import 'package:sam_bridge/roster/use_cases/ports/student_position.dart';

import '../l10n/localized_app.dart';

StudentSummary studentSummary({
  String id = '1',
  String name = 'Jane Doe',
  String location = 'Some Location',
  ReportedInstrument? instrument,
  StudentPosition position = const LeveledPosition([Level.practice]),
}) => StudentSummary(
  id: id,
  name: name,
  position: position,
  location: location,
  instrument: instrument,
);

Future<StudentsPresenter> pumpRoster(
  WidgetTester tester,
  List<StudentSummary> students, {
  Locale locale = portuguese,
}) async {
  final StudentsPresenter presenter = presenterAnswering([
    StudentsRetrieved(students),
  ]);

  await pumpStudents(tester, presenter, locale: locale);

  return presenter;
}

StudentsPresenter presenterAnswering(List<RetrieveStudentsOutcome> outcomes) {
  final List<RetrieveStudentsOutcome> remaining = [...outcomes];

  return StudentsPresenter(retrieveStudents: () async => remaining.removeAt(0));
}

Future<void> pumpStudents(
  WidgetTester tester,
  StudentsPresenter presenter, {
  Locale locale = portuguese,
}) async {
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
    BlocSignalProvider<StudentsPresenter>.value(
      value: presenter,
      child: localizedRouterApp(router, locale: locale),
    ),
  );
  await tester.pumpAndSettle();
}

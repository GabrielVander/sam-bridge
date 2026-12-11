import 'package:bloc_signals_flutter/bloc_signals_flutter.dart';
import 'package:material_ui/material_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:sam_bridge/roster/adapters/students_presenter.dart';
import 'package:sam_bridge/roster/infrastructure/students_screen.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';
import 'package:sam_bridge/musician_level/use_cases/ports/level.dart';
import 'package:sam_bridge/roster/use_cases/ports/instrument.dart';
import 'package:sam_bridge/roster/use_cases/ports/retrieve_students_use_case.dart';
import 'package:sam_bridge/roster/use_cases/ports/student_position.dart';

import 'localization.dart';
import 'pending.dart';

StudentSummary studentSummary({
  String id = '1',
  String name = 'Jane Doe',
  String location = 'Some Location',
  ReportedInstrument? instrument,
  StudentPosition position = Positions.practice,
}) => StudentSummary(
  id: id,
  name: name,
  position: position,
  location: location,
  instrument: instrument,
);

RetrieveStudentsOutcome rosterFailed(ErrorReport report) =>
    RetrieveStudentsFailed(report);

Pending<RetrieveStudentsOutcome> pendingRoster() => Pending();

abstract final class Positions {
  static const StudentPosition candidate = LeveledPosition([Level.candidate]);
  static const StudentPosition practice = LeveledPosition([Level.practice]);
  static const StudentPosition youthService = LeveledPosition([
    Level.youthService,
  ]);
  static const StudentPosition officialService = LeveledPosition([
    Level.officialService,
  ]);
  static const StudentPosition officialized = LeveledPosition([
    Level.officialized,
  ]);
  static const StudentPosition youthServiceHalfHour = LeveledPosition([
    Level.youthService,
    Level.halfHour,
  ]);
  static const StudentPosition youthServicePractice = LeveledPosition([
    Level.youthService,
    Level.practice,
  ]);
  static const StudentPosition gemSecretary = GemSecretaryPosition();

  static StudentPosition invalid(String raw) => UnrecognizedPosition(raw);
}

Future<StudentsPresenter> pumpRoster(
  WidgetTester tester,
  List<StudentSummary> students, {
  Locale locale = portuguese,
}) async {
  final StudentsPresenter presenter = presenterAnswering([
    rosterLoaded(students),
  ]);

  await pumpStudents(tester, presenter, locale: locale);

  return presenter;
}

StudentsPresenter presenterAnswering(List<RetrieveStudentsOutcome> outcomes) {
  final List<RetrieveStudentsOutcome> remaining = [...outcomes];

  return StudentsPresenter(retrieveStudents: () async => remaining.removeAt(0));
}

RetrieveStudentsOutcome rosterLoaded(List<StudentSummary> students) =>
    StudentsRetrieved(students);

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

abstract final class Instruments {
  static const ReportedInstrument violin = KnownInstrument(Instrument.violin);
  static const ReportedInstrument viola = KnownInstrument(Instrument.viola);
  static const ReportedInstrument cello = KnownInstrument(Instrument.cello);
  static const ReportedInstrument flute = KnownInstrument(Instrument.flute);
  static const ReportedInstrument oboe = KnownInstrument(Instrument.oboe);
  static const ReportedInstrument bassoon = KnownInstrument(Instrument.bassoon);
  static const ReportedInstrument clarinet = KnownInstrument(
    Instrument.clarinet,
  );
  static const ReportedInstrument altoClarinet = KnownInstrument(
    Instrument.altoClarinet,
  );
  static const ReportedInstrument bassClarinet = KnownInstrument(
    Instrument.bassClarinet,
  );
  static const ReportedInstrument altoSaxophone = KnownInstrument(
    Instrument.altoSaxophone,
  );
  static const ReportedInstrument curvedSopranoSaxophone = KnownInstrument(
    Instrument.curvedSopranoSaxophone,
  );
  static const ReportedInstrument straightSopranoSaxophone = KnownInstrument(
    Instrument.straightSopranoSaxophone,
  );
  static const ReportedInstrument tenorSaxophone = KnownInstrument(
    Instrument.tenorSaxophone,
  );
  static const ReportedInstrument trumpet = KnownInstrument(Instrument.trumpet);
  static const ReportedInstrument cornet = KnownInstrument(Instrument.cornet);
  static const ReportedInstrument flugelhorn = KnownInstrument(
    Instrument.flugelhorn,
  );
  static const ReportedInstrument frenchHorn = KnownInstrument(
    Instrument.frenchHorn,
  );
  static const ReportedInstrument trombone = KnownInstrument(
    Instrument.trombone,
  );
  static const ReportedInstrument euphonium = KnownInstrument(
    Instrument.euphonium,
  );
  static const ReportedInstrument tuba = KnownInstrument(Instrument.tuba);
  static const ReportedInstrument englishHorn = KnownInstrument(
    Instrument.englishHorn,
  );
  static const ReportedInstrument contraltoViolin = KnownInstrument(
    Instrument.contraltoViolin,
  );

  static ReportedInstrument unknown(String raw) => UnrecognizedInstrument(raw);
}

import 'package:bloc_signals_flutter/bloc_signals_flutter.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:sam_bridge/roster/adapters/students_presenter.dart';
import 'package:sam_bridge/roster/infrastructure/students_screen.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';
import 'package:sam_bridge/rust/api/roster.dart';

import 'errors.dart';
import 'localization.dart';
import 'pending.dart';

StudentSummaryDto studentSummary({
  String id = '1',
  String name = 'Jane Doe',
  String location = 'Some Location',
  InstrumentDto? instrument,
  StudentPositionDto position = const StudentPositionDto.practice(),
}) => StudentSummaryDto(
  id: id,
  name: name,
  position: position,
  location: location,
  instrument: instrument,
);

RetrieveAllAvailableStudentsOutcomeDto rosterFailed(ErrorReport report) =>
    RetrieveAllAvailableStudentsOutcomeDto.failure(report: dtoOf(report));

Pending<RetrieveAllAvailableStudentsOutcomeDto> pendingRoster() => Pending();

abstract final class Positions {
  static const StudentPositionDto candidate = StudentPositionDto.candidate();
  static const StudentPositionDto practice = StudentPositionDto.practice();
  static const StudentPositionDto youthService =
      StudentPositionDto.youthService();
  static const StudentPositionDto officialService =
      StudentPositionDto.officialService();
  static const StudentPositionDto officialized =
      StudentPositionDto.officialized();
  static const StudentPositionDto youthServiceHalfHour =
      StudentPositionDto.youthServiceHalfHour();
  static const StudentPositionDto youthServicePractice =
      StudentPositionDto.youthServicePractice();
  static const StudentPositionDto gemSecretary =
      StudentPositionDto.gemSecretary();

  static StudentPositionDto invalid(String raw) =>
      StudentPositionDto.invalid(raw: raw);
}

Future<StudentsPresenter> pumpRoster(
  WidgetTester tester,
  List<StudentSummaryDto> students, {
  Locale locale = portuguese,
}) async {
  final StudentsPresenter presenter = presenterAnswering([
    rosterLoaded(students),
  ]);

  await pumpStudents(tester, presenter, locale: locale);

  return presenter;
}

StudentsPresenter presenterAnswering(
  List<RetrieveAllAvailableStudentsOutcomeDto> outcomes,
) {
  final List<RetrieveAllAvailableStudentsOutcomeDto> remaining = [...outcomes];

  return StudentsPresenter(retrieveStudents: () async => remaining.removeAt(0));
}

RetrieveAllAvailableStudentsOutcomeDto rosterLoaded(
  List<StudentSummaryDto> students,
) => RetrieveAllAvailableStudentsOutcomeDto.success(students: students);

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
  static const InstrumentDto violin = InstrumentDto.violin();
  static const InstrumentDto viola = InstrumentDto.viola();
  static const InstrumentDto cello = InstrumentDto.cello();
  static const InstrumentDto flute = InstrumentDto.flute();
  static const InstrumentDto oboe = InstrumentDto.oboe();
  static const InstrumentDto bassoon = InstrumentDto.bassoon();
  static const InstrumentDto clarinet = InstrumentDto.clarinet();
  static const InstrumentDto altoClarinet = InstrumentDto.altoClarinet();
  static const InstrumentDto bassClarinet = InstrumentDto.bassClarinet();
  static const InstrumentDto altoSaxophone = InstrumentDto.altoSaxophone();
  static const InstrumentDto curvedSopranoSaxophone =
      InstrumentDto.curvedSopranoSaxophone();
  static const InstrumentDto straightSopranoSaxophone =
      InstrumentDto.straightSopranoSaxophone();
  static const InstrumentDto tenorSaxophone = InstrumentDto.tenorSaxophone();
  static const InstrumentDto trumpet = InstrumentDto.trumpet();
  static const InstrumentDto cornet = InstrumentDto.cornet();
  static const InstrumentDto flugelhorn = InstrumentDto.flugelhorn();
  static const InstrumentDto frenchHorn = InstrumentDto.frenchHorn();
  static const InstrumentDto trombone = InstrumentDto.trombone();
  static const InstrumentDto euphonium = InstrumentDto.euphonium();
  static const InstrumentDto tuba = InstrumentDto.tuba();
  static const InstrumentDto englishHorn = InstrumentDto.englishHorn();
  static const InstrumentDto contraltoViolin = InstrumentDto.contraltoViolin();

  static InstrumentDto unknown(String raw) => InstrumentDto.unknown(raw: raw);
}

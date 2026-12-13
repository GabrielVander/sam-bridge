import 'package:bloc_signals_flutter/bloc_signals_flutter.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:sam_bridge/lessons/adapters/lessons_presenter.dart';
import 'package:sam_bridge/lessons/infrastructure/student_screen.dart';
import 'package:sam_bridge/lessons/use_cases/ports/assess_student_progress_use_case.dart';
import 'package:sam_bridge/lessons/use_cases/ports/retrieve_student_lessons_use_case.dart';

import '../l10n/localized_app.dart';

/// SAM answers each load of the lessons with the next of [lessons].
Future<void> pumpStudent(
  WidgetTester tester, {
  String? studentName,
  List<RetrieveStudentLessonsOutcome> lessons = const [
    LessonsRetrieved(StudentLessons()),
  ],
  AssessStudentProgressOutcome progress = const NoInstrumentAssigned(),
  Locale locale = portuguese,
}) async {
  final answers = [...lessons];
  final presenter = LessonsPresenter(
    retrieveStudentLessons: ({required studentId}) async => answers.removeAt(0),
    assessStudentProgress: ({required studentId}) async => progress,
  );

  await tester.pumpWidget(
    BlocSignalProvider<LessonsPresenter>.value(
      value: presenter,
      child: localizedApp(
        locale: locale,
        home: StudentScreen(studentId: '500132', studentName: studentName),
      ),
    ),
  );
  await tester.pumpAndSettle();
}

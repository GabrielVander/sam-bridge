import 'package:bloc_signals_flutter/bloc_signals_flutter.dart';
import 'package:material_ui/material_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/lessons/adapters/lessons_presenter.dart';
import 'package:sam_bridge/lessons/infrastructure/student_screen.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';
import 'package:sam_bridge/lessons/use_cases/ports/clef.dart';
import 'package:sam_bridge/lessons/use_cases/ports/retrieve_student_lessons_use_case.dart';
import 'package:sam_bridge/lessons/use_cases/ports/assess_student_progress_use_case.dart';
import 'package:sam_bridge/musician_level/use_cases/ports/level.dart';

import 'localization.dart';
import 'pending.dart';

Lesson lesson({
  String? id,
  (int, int, int)? date,
  (String, String)? phase,
  (String, String)? page,
  (String, String)? lesson,
  Clef? clef,
  String? description,
  String? instructor,
  String? method,
}) => Lesson(
  id: id,
  date: date == null ? null : DateTime(date.$1, date.$2, date.$3),
  phase: _range(phase),
  page: _range(page),
  lesson: _range(lesson),
  clef: clef,
  description: description,
  instructor: instructor,
  method: method,
);

Lesson completeLesson({Clef clef = Clef.g}) => lesson(
  id: '1',
  date: (2024, 2, 1),
  phase: ('2', '2'),
  page: ('10', '10'),
  lesson: ('3', '3'),
  clef: clef,
  description: 'Escalas maiores',
  instructor: 'Maria Souza',
);

Range? _range((String, String)? range) =>
    range == null ? null : Range(range.$1, range.$2);

StudentLessons studentLessons({
  List<Lesson> msa = const [],
  List<Lesson> method = const [],
}) => StudentLessons(msa: msa, method: method);

Pending<RetrieveStudentLessonsOutcome> pendingLessons() => Pending();

RetrieveStudentLessonsOutcome lessonsFailed(ErrorReport report) =>
    RetrieveStudentLessonsFailed(report);

Checkpoint achievedCheckpoint(Level level) =>
    _checkpoint(level, CheckpointStatus.achieved);

Checkpoint _checkpoint(Level level, CheckpointStatus status) =>
    Checkpoint(level: level, status: status, msaMet: true, methodMet: true);

Checkpoint readyForExamCheckpoint(Level level) =>
    _checkpoint(level, CheckpointStatus.readyForExam);

Checkpoint pendingCheckpoint(Level level) =>
    _checkpoint(level, CheckpointStatus.pending);

ProgressAssessment progressAssessment({
  List<Checkpoint> checkpoints = const [],
  double msaRelativePercent = 0,
  double methodRelativePercent = 0,
  double combinedPercent = 0,
  double overallCheckpointPercent = 0,
  Level? nextLevel,
}) => ProgressAssessment(
  checkpoints: checkpoints,
  msaRelativePercent: msaRelativePercent,
  methodRelativePercent: methodRelativePercent,
  combinedPercent: combinedPercent,
  overallCheckpointPercent: overallCheckpointPercent,
  nextLevel: nextLevel,
);

AssessStudentProgressOutcome progressAssessed(ProgressAssessment assessment) =>
    ProgressAssessed(assessment);

AssessStudentProgressOutcome levelNotRecognized(String raw) =>
    UnknownLevel(raw);

AssessStudentProgressOutcome notAMusician() => const NotAMusician();

AssessStudentProgressOutcome progressFailed(ErrorReport report) =>
    AssessStudentProgressFailed(report);

Future<void> pumpStudentWithMsa(
  WidgetTester tester,
  List<Lesson> msa, {
  Locale locale = portuguese,
}) => pumpStudent(
  tester,
  lessons: [lessonsRetrieved(studentLessons(msa: msa))],
  locale: locale,
);

Future<void> pumpStudentWithMethod(
  WidgetTester tester,
  List<Lesson> method,
) async {
  await pumpStudent(
    tester,
    lessons: [lessonsRetrieved(studentLessons(method: method))],
  );
  await openMethodTab(tester);
}

Future<void> openMethodTab(WidgetTester tester) async {
  await tester.tap(find.textContaining('Método ('));
  await tester.pumpAndSettle();
}

Future<void> pumpStudent(
  WidgetTester tester, {
  String? studentName,
  List<RetrieveStudentLessonsOutcome> lessons = const [],
  AssessStudentProgressOutcome? progress,
  Locale locale = portuguese,
}) async {
  await tester.pumpWidget(
    _studentApp(
      studentName: studentName,
      lessons: lessons,
      progress: progress,
      locale: locale,
    ),
  );
  await tester.pumpAndSettle();
}

Widget _studentApp({
  String? studentName,
  List<RetrieveStudentLessonsOutcome> lessons = const [],
  AssessStudentProgressOutcome? progress,
  Locale locale = portuguese,
}) {
  final remainingLessons = [...lessons];

  return MultiBlocSignalProvider(
    providers: [
      BlocSignalProvider<LessonsPresenter>.value(
        value: LessonsPresenter(
          retrieveStudentLessons: ({required studentId}) async =>
              remainingLessons.isEmpty
              ? lessonsRetrieved()
              : remainingLessons.removeAt(0),
          assessStudentProgress: ({required studentId}) async =>
              progress ?? noInstrumentAssigned(),
        ),
      ),
    ],
    child: localizedApp(
      locale: locale,
      home: StudentScreen(studentId: '500132', studentName: studentName),
    ),
  );
}

RetrieveStudentLessonsOutcome lessonsRetrieved([
  StudentLessons lessons = const StudentLessons(),
]) => LessonsRetrieved(lessons);

AssessStudentProgressOutcome noInstrumentAssigned() =>
    const NoInstrumentAssigned();

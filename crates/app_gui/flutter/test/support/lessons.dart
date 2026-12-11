import 'package:bloc_signals_flutter/bloc_signals_flutter.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/lessons/adapters/lessons_presenter.dart';
import 'package:sam_bridge/lessons/infrastructure/student_screen.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';
import 'package:sam_bridge/lessons/use_cases/ports/clef.dart';
import 'package:sam_bridge/lessons/use_cases/ports/retrieve_student_lessons_use_case.dart';
import 'package:sam_bridge/rust/api/progress.dart';

import 'errors.dart';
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

abstract final class Levels {
  static const ProgressionLevelDto candidate = ProgressionLevelDto.candidate;
  static const ProgressionLevelDto practice = ProgressionLevelDto.practice;
  static const ProgressionLevelDto youthService =
      ProgressionLevelDto.youthService;
  static const ProgressionLevelDto officialService =
      ProgressionLevelDto.officialService;
  static const ProgressionLevelDto officialized =
      ProgressionLevelDto.officialized;
}

CheckpointDto achievedCheckpoint(ProgressionLevelDto level) =>
    _checkpoint(level, CheckpointStatusDto.achieved);

CheckpointDto _checkpoint(
  ProgressionLevelDto level,
  CheckpointStatusDto status,
) => CheckpointDto(
  level: level,
  status: status,
  requirement: const RequirementStatusDto(msaMet: true, methodMet: true),
);

CheckpointDto readyForExamCheckpoint(ProgressionLevelDto level) =>
    _checkpoint(level, CheckpointStatusDto.readyForExam);

CheckpointDto pendingCheckpoint(ProgressionLevelDto level) =>
    _checkpoint(level, CheckpointStatusDto.pending);

ProgressAssessmentDto progressAssessment({
  List<CheckpointDto> checkpoints = const [],
  double msaRelativePercent = 0,
  double methodRelativePercent = 0,
  double combinedPercent = 0,
  double overallCheckpointPercent = 0,
  ProgressionLevelDto? nextLevel,
}) => ProgressAssessmentDto(
  checkpoints: checkpoints,
  msaRelativePercent: msaRelativePercent,
  methodRelativePercent: methodRelativePercent,
  combinedPercent: combinedPercent,
  overallCheckpointPercent: overallCheckpointPercent,
  nextLevel: nextLevel,
);

AssessStudentProgressOutcomeDto progressAssessed(
  ProgressAssessmentDto assessment,
) => AssessStudentProgressOutcomeDto.success(assessment: assessment);

AssessStudentProgressOutcomeDto levelNotRecognized(String raw) =>
    AssessStudentProgressOutcomeDto.unknownLevel(rawLevel: raw);

AssessStudentProgressOutcomeDto notAMusician() =>
    const AssessStudentProgressOutcomeDto.notAMusician();

AssessStudentProgressOutcomeDto progressFailed(ErrorReport report) =>
    AssessStudentProgressOutcomeDto.failure(report: dtoOf(report));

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
  AssessStudentProgressOutcomeDto? progress,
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
  AssessStudentProgressOutcomeDto? progress,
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

AssessStudentProgressOutcomeDto noInstrumentAssigned() =>
    const AssessStudentProgressOutcomeDto.noInstrumentAssigned();

import 'package:bloc_signals_flutter/bloc_signals_flutter.dart';
import 'package:flutter/material.dart';
import 'package:flutter_application/evaluation_form/evaluation_form_presenter.dart';
import 'package:flutter_application/lessons/lessons_presenter.dart';
import 'package:flutter_application/lessons/student_screen.dart';
import 'package:flutter_application/rust/api/error_report.dart';
import 'package:flutter_application/rust/api/lessons.dart';
import 'package:flutter_application/rust/api/progress.dart';
import 'package:flutter_test/flutter_test.dart';

import 'evaluation_form.dart';
import 'localization.dart';
import 'pending.dart';

LessonDto lesson({
  String? id,
  (int, int, int)? date,
  (String, String)? phase,
  (String, String)? page,
  (String, String)? lesson,
  ClefDto? clef,
  String? description,
  String? instructor,
  String? method,
}) => LessonDto(
  id: id,
  date: date == null
      ? null
      : DateDto(year: date.$1, month: date.$2, day: date.$3),
  phase: _range(phase),
  page: _range(page),
  lesson: _range(lesson),
  clef: clef,
  description: description,
  instructor: instructor,
  method: method,
);

RangeDto? _range((String, String)? range) =>
    range == null ? null : RangeDto(from: range.$1, to: range.$2);

abstract final class Clefs {
  static const g = ClefDto.g;
  static const c = ClefDto.c;
  static const f = ClefDto.f;
}

StudentLessonsDto studentLessons({
  List<LessonDto> msa = const [],
  List<LessonDto> method = const [],
}) => StudentLessonsDto(msa: msa, method: method);

Pending<RetrieveStudentLessonsOutcomeDto> pendingLessons() => Pending();

RetrieveStudentLessonsOutcomeDto lessonsFailed(ErrorReportDto report) =>
    RetrieveStudentLessonsOutcomeDto.failure(report: report);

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

AssessStudentProgressOutcomeDto progressFailed(ErrorReportDto report) =>
    AssessStudentProgressOutcomeDto.failure(report: report);

Future<void> pumpStudent(
  WidgetTester tester, {
  List<RetrieveStudentLessonsOutcomeDto> lessons = const [],
  AssessStudentProgressOutcomeDto? progress,
  EvaluationFormPresenter? evaluationFormPresenter,
  Locale locale = portuguese,
}) async {
  await tester.pumpWidget(
    _studentApp(
      lessons: lessons,
      progress: progress,
      evaluationFormPresenter: evaluationFormPresenter,
      locale: locale,
    ),
  );
  await tester.pumpAndSettle();
}

/// The progress indicator of a form being generated never lets `pumpAndSettle` finish.
Future<void> pumpStudentWhileGenerating(
  WidgetTester tester,
  EvaluationFormPresenter evaluationFormPresenter,
) async {
  await tester.pumpWidget(
    _studentApp(evaluationFormPresenter: evaluationFormPresenter),
  );
  await tester.pump();
  await tester.pump();
}

Widget _studentApp({
  List<RetrieveStudentLessonsOutcomeDto> lessons = const [],
  AssessStudentProgressOutcomeDto? progress,
  EvaluationFormPresenter? evaluationFormPresenter,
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
      BlocSignalProvider<EvaluationFormPresenter>.value(
        value: evaluationFormPresenter ?? fakeEvaluationFormPresenter(),
      ),
    ],
    child: localizedApp(
      locale: locale,
      home: const StudentScreen(studentId: '500132'),
    ),
  );
}

RetrieveStudentLessonsOutcomeDto lessonsRetrieved([
  StudentLessonsDto lessons = const StudentLessonsDto(msa: [], method: []),
]) => RetrieveStudentLessonsOutcomeDto.success(lessons: lessons);

AssessStudentProgressOutcomeDto noInstrumentAssigned() =>
    const AssessStudentProgressOutcomeDto.noInstrumentAssigned();

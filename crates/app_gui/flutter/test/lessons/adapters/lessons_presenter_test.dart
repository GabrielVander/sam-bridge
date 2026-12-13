import 'dart:async';

import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_reason.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';
import 'package:sam_bridge/lessons/adapters/lessons_presenter.dart';
import 'package:sam_bridge/lessons/use_cases/ports/assess_student_progress_use_case.dart';
import 'package:sam_bridge/lessons/use_cases/ports/retrieve_student_lessons_use_case.dart';
import 'package:sam_bridge/musician_level/use_cases/ports/level.dart';

const _report = ErrorReport(
  reason: ErrorReason.network,
  details: 'connection refused',
);

void main() {
  group('loading the lessons', () {
    test('waits until a student is asked for', () {
      final presenter = presenterWith();

      expect(presenter.stateValue, isA<LessonsIdle>());
    });

    test('is in progress until SAM answers', () async {
      final answer = Completer<RetrieveStudentLessonsOutcome>();
      final presenter = presenterWith(
        retrieveLessons: ({required studentId}) => answer.future,
      );

      final loading = presenter.load('500132');
      expect(presenter.stateValue, isA<LessonsLoading>());

      answer.complete(const LessonsRetrieved(StudentLessons()));
      await loading;
      expect(presenter.stateValue, isA<LessonsLoaded>());
    });

    test('keeps MSA and method lessons apart', () async {
      final presenter = presenterWith(
        retrieveLessons: ({required studentId}) async => const LessonsRetrieved(
          StudentLessons(
            msa: [Lesson(id: '1')],
            method: [
              Lesson(id: '2'),
              Lesson(id: '3'),
            ],
          ),
        ),
      );

      await presenter.load('500132');

      final view = loaded(presenter).view;
      expect(view.msa.map((lesson) => lesson.id), ['1']);
      expect(view.method.map((lesson) => lesson.id), ['2', '3']);
    });

    test('asks for the lessons and the progress of the same student', () async {
      final asked = <String>[];
      final presenter = presenterWith(
        retrieveLessons: ({required studentId}) async {
          asked.add('lessons of $studentId');
          return const LessonsRetrieved(StudentLessons());
        },
        assessProgress: ({required studentId}) async {
          asked.add('progress of $studentId');
          return const NoInstrumentAssigned();
        },
      );

      await presenter.load('500132');

      expect(
        asked,
        unorderedEquals(['lessons of 500132', 'progress of 500132']),
      );
    });

    test('says why when it fails, whatever became of the progress', () async {
      const progressReport = ErrorReport(
        reason: ErrorReason.generic,
        details: 'progress down',
      );
      final presenter = presenterWith(
        retrieveLessons: ({required studentId}) async =>
            const RetrieveStudentLessonsFailed(_report),
        assessProgress: ({required studentId}) async =>
            const AssessStudentProgressFailed(progressReport),
      );

      await presenter.load('500132');

      expect(
        presenter.stateValue,
        isA<LessonsFailure>().having((state) => state.report, 'why', _report),
      );
    });
  });

  group('the progress shown with the lessons', () {
    test('is the assessment when there is one', () async {
      const assessment = ProgressAssessment(
        checkpoints: [],
        msaRelativePercent: 50,
        methodRelativePercent: 25,
        combinedPercent: 37.5,
        overallCheckpointPercent: 60,
        nextLevel: Level.officialService,
      );

      expect(
        await progressFor(const ProgressAssessed(assessment)),
        isA<ProgressAvailable>().having(
          (progress) => progress.view,
          'assessment',
          assessment,
        ),
      );
    });

    test('says when the student has no instrument', () async {
      expect(
        await progressFor(const NoInstrumentAssigned()),
        isA<ProgressNoInstrumentAssigned>(),
      );
    });

    test('says when the student is not a musician', () async {
      expect(
        await progressFor(const NotAMusician()),
        isA<ProgressNotAMusician>(),
      );
    });

    test('keeps what SAM wrote for a level it does not recognise', () async {
      expect(
        await progressFor(const UnknownLevel('EXÓTICO')),
        isA<ProgressUnknownLevel>().having(
          (progress) => progress.raw,
          'level',
          'EXÓTICO',
        ),
      );
    });

    test('says why when it could not be assessed', () async {
      expect(
        await progressFor(const AssessStudentProgressFailed(_report)),
        isA<ProgressUnavailable>().having(
          (progress) => progress.report,
          'why',
          _report,
        ),
      );
    });
  });

  group('opening another student while the first is still loading', () {
    late Map<String, Completer<RetrieveStudentLessonsOutcome>> answers;
    late LessonsPresenter presenter;

    setUp(() {
      answers = {'first': Completer(), 'second': Completer()};
      presenter = presenterWith(
        retrieveLessons: ({required studentId}) => answers[studentId]!.future,
      );
    });

    const lateAnswers = <String, RetrieveStudentLessonsOutcome>{
      'lessons': LessonsRetrieved(StudentLessons(msa: [Lesson(id: 'first')])),
      'failure': RetrieveStudentLessonsFailed(_report),
    };

    for (final MapEntry(key: name, value: answer) in lateAnswers.entries) {
      test("ignores the first student's late $name", () async {
        final first = presenter.load('first');
        final second = presenter.load('second');

        answers['second']!.complete(
          const LessonsRetrieved(StudentLessons(msa: [Lesson(id: 'second')])),
        );
        await second;
        answers['first']!.complete(answer);
        await first;

        expect(loaded(presenter).view.msa.single.id, 'second');
      });
    }
  });
}

Future<ProgressStatus> progressFor(AssessStudentProgressOutcome outcome) async {
  final presenter = presenterWith(
    assessProgress: ({required studentId}) async => outcome,
  );
  await presenter.load('500132');
  return loaded(presenter).progress;
}

LessonsLoaded loaded(LessonsPresenter presenter) =>
    presenter.stateValue as LessonsLoaded;

LessonsPresenter presenterWith({
  RetrieveStudentLessonsUseCase retrieveLessons = _retrieveNoLessons,
  AssessStudentProgressUseCase assessProgress = _findNoInstrument,
}) => LessonsPresenter(
  retrieveStudentLessons: retrieveLessons,
  assessStudentProgress: assessProgress,
);

Future<RetrieveStudentLessonsOutcome> _retrieveNoLessons({
  required String studentId,
}) async => const LessonsRetrieved(StudentLessons());

Future<AssessStudentProgressOutcome> _findNoInstrument({
  required String studentId,
}) async => const NoInstrumentAssigned();

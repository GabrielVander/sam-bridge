import 'dart:async';

import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_reason.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';
import 'package:sam_bridge/lessons/adapters/lessons_presenter.dart';
import 'package:sam_bridge/lessons/use_cases/ports/assess_student_progress_use_case.dart';
import 'package:sam_bridge/lessons/use_cases/ports/retrieve_student_lessons_use_case.dart';
import 'package:sam_bridge/musician_level/use_cases/ports/level.dart';

import '../../support/lessons.dart';

void main() {
  group('LessonsCubitSignal', () {
    test('starts idle', () {
      final cubit = _buildCubit();

      expect(cubit.stateValue, isA<LessonsIdle>());
    });

    test('load() transitions Idle -> Loading -> Loaded on success', () async {
      final lessons = Completer<RetrieveStudentLessonsOutcome>();
      final cubit = _buildCubit(
        retrieveStudentLessons: ({required studentId}) => lessons.future,
      );

      final loadFuture = cubit.load('500132');
      expect(cubit.stateValue, isA<LessonsLoading>());

      lessons.complete(
        LessonsRetrieved(
          StudentLessons(
            msa: [lesson(id: '1')],
            method: [
              lesson(id: '2'),
              lesson(id: '3'),
            ],
          ),
        ),
      );
      await loadFuture;

      final state = cubit.stateValue;
      expect(state, isA<LessonsLoaded>());
      final loaded = state as LessonsLoaded;
      expect(loaded.view.msa, hasLength(1));
      expect(loaded.view.method, hasLength(2));
    });

    test(
      'load() transitions Loading -> Failure carrying the mapped error report',
      () async {
        final cubit = _buildCubit(
          retrieveStudentLessons: ({required studentId}) async =>
              RetrieveStudentLessonsFailed(
                ErrorReport(
                  reason: ErrorReason.network,
                  details: "Request failed for operation 'student_lessons'",
                ),
              ),
        );

        await cubit.load('500132');

        final state = cubit.stateValue;
        expect(state, isA<LessonsFailure>());
        expect(
          (state as LessonsFailure).report,
          const ErrorReport(
            reason: ErrorReason.network,
            details: "Request failed for operation 'student_lessons'",
          ),
        );
      },
    );

    test(
      'load() fails with the lessons error when both use cases fail',
      () async {
        final cubit = _buildCubit(
          retrieveStudentLessons: ({required studentId}) async =>
              RetrieveStudentLessonsFailed(
                ErrorReport(
                  reason: ErrorReason.network,
                  details: 'lessons down',
                ),
              ),
          assessStudentProgress: ({required studentId}) async =>
              AssessStudentProgressFailed(
                ErrorReport(
                  reason: ErrorReason.network,
                  details: 'progress down',
                ),
              ),
        );

        await cubit.load('500132');

        final state = cubit.stateValue as LessonsFailure;
        expect(state.report.details, contains('lessons down'));
      },
    );

    test('load() passes the student id through to both use cases', () async {
      String? receivedLessonsId;
      String? receivedProgressId;
      final cubit = _buildCubit(
        retrieveStudentLessons: ({required studentId}) async {
          receivedLessonsId = studentId;
          return const LessonsRetrieved(StudentLessons());
        },
        assessStudentProgress: ({required studentId}) async {
          receivedProgressId = studentId;
          return const NoInstrumentAssigned();
        },
      );

      await cubit.load('999999');

      expect(receivedLessonsId, '999999');
      expect(receivedProgressId, '999999');
    });

    test('a successful progress outcome maps to ProgressAvailable', () async {
      final cubit = _buildCubit(
        assessStudentProgress: ({required studentId}) async => ProgressAssessed(
          progressAssessment(
            msaRelativePercent: 50,
            methodRelativePercent: 25,
            combinedPercent: 37.5,
            overallCheckpointPercent: 60,
            nextLevel: Level.officialService,
          ),
        ),
      );

      await cubit.load('500132');

      final loaded = cubit.stateValue as LessonsLoaded;
      expect(loaded.progress, isA<ProgressAvailable>());
      final progress = loaded.progress as ProgressAvailable;
      expect(progress.view.nextLevel, Level.officialService);
      expect(progress.view.overallCheckpointPercent, 60);
    });

    test('an unknown-level progress outcome maps to ProgressUnknownLevel without failing the whole screen', () async {
      final cubit = _buildCubit(
        assessStudentProgress: ({required studentId}) async =>
            UnknownLevel('EXÓTICO'),
      );

      await cubit.load('500132');

      final state = cubit.stateValue;
      expect(state, isA<LessonsLoaded>());
      final loaded = state as LessonsLoaded;
      expect(loaded.progress, isA<ProgressUnknownLevel>());
      expect((loaded.progress as ProgressUnknownLevel).raw, 'EXÓTICO');
    });

    test('a progress failure maps to ProgressUnavailable carrying the error report, without failing the whole screen', () async {
      final cubit = _buildCubit(
        assessStudentProgress: ({required studentId}) async =>
            AssessStudentProgressFailed(
              ErrorReport(
                reason: ErrorReason.sessionExpired,
                details: 'Session expired',
              ),
            ),
      );

      await cubit.load('500132');

      final loaded = cubit.stateValue as LessonsLoaded;
      expect(loaded.progress, isA<ProgressUnavailable>());
      expect(
        (loaded.progress as ProgressUnavailable).report,
        const ErrorReport(
          reason: ErrorReason.sessionExpired,
          details: 'Session expired',
        ),
      );
    });

    test('a non-musician maps to ProgressNotAMusician', () async {
      final cubit = _buildCubit(
        assessStudentProgress: ({required studentId}) async =>
            const NotAMusician(),
      );

      await cubit.load('500132');

      final loaded = cubit.stateValue as LessonsLoaded;
      expect(loaded.progress, isA<ProgressNotAMusician>());
    });

    test(
      "a superseded load's lessons never replace the latest student's",
      () async {
        final pending = {
          'A': Completer<RetrieveStudentLessonsOutcome>(),
          'B': Completer<RetrieveStudentLessonsOutcome>(),
        };
        final cubit = _buildCubit(
          retrieveStudentLessons: ({required studentId}) =>
              pending[studentId]!.future,
        );

        final loadA = cubit.load('A');
        final loadB = cubit.load('B');
        pending['B']!.complete(
          LessonsRetrieved(StudentLessons(msa: [lesson(id: 'B')])),
        );
        await loadB;
        pending['A']!.complete(
          LessonsRetrieved(StudentLessons(msa: [lesson(id: 'A')])),
        );
        await loadA;

        final loaded = cubit.stateValue as LessonsLoaded;
        expect(loaded.view.msa.single.id, 'B');
      },
    );

    test(
      "a superseded load's failure never replaces the latest student's lessons",
      () async {
        final pending = {
          'A': Completer<RetrieveStudentLessonsOutcome>(),
          'B': Completer<RetrieveStudentLessonsOutcome>(),
        };
        final cubit = _buildCubit(
          retrieveStudentLessons: ({required studentId}) =>
              pending[studentId]!.future,
        );

        final loadA = cubit.load('A');
        final loadB = cubit.load('B');
        pending['B']!.complete(const LessonsRetrieved(StudentLessons()));
        await loadB;
        pending['A']!.complete(
          RetrieveStudentLessonsFailed(
            ErrorReport(reason: ErrorReason.network, details: 'A failed'),
          ),
        );
        await loadA;

        expect(cubit.stateValue, isA<LessonsLoaded>());
      },
    );
  });
}

LessonsPresenter _buildCubit({
  RetrieveStudentLessonsUseCase? retrieveStudentLessons,
  AssessStudentProgressUseCase? assessStudentProgress,
}) => LessonsPresenter(
  retrieveStudentLessons:
      retrieveStudentLessons ??
      ({required studentId}) async => const LessonsRetrieved(StudentLessons()),
  assessStudentProgress:
      assessStudentProgress ??
      ({required studentId}) async => const NoInstrumentAssigned(),
);

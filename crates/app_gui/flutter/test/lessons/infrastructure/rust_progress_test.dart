import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_reason.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';
import 'package:sam_bridge/lessons/infrastructure/rust_progress.dart';
import 'package:sam_bridge/lessons/use_cases/ports/assess_student_progress_use_case.dart';
import 'package:sam_bridge/musician_level/use_cases/ports/level.dart';
import 'package:sam_bridge/rust/api/error_report.dart';
import 'package:sam_bridge/rust/api/progress.dart';

void main() {
  group('RustProgress.assessStudentProgress', () {
    test('asks Rust to assess the given student', () async {
      final List<String> asked = [];
      final progress = RustProgress(
        assessStudentProgress: ({required studentId}) async {
          asked.add(studentId);
          return const AssessStudentProgressOutcomeDto.notAMusician();
        },
      );

      await progress.assessStudentProgress(studentId: '500132');

      expect(asked, ['500132']);
    });

    test('an assessment keeps its checkpoints and percentages', () async {
      final outcome = await progressAnswering(
        const AssessStudentProgressOutcomeDto.success(
          assessment: ProgressAssessmentDto(
            checkpoints: [
              CheckpointDto(
                level: ProgressionLevelDto.candidate,
                status: CheckpointStatusDto.achieved,
                requirement: RequirementStatusDto(
                  msaMet: true,
                  methodMet: false,
                ),
              ),
            ],
            msaRelativePercent: 50,
            methodRelativePercent: 10,
            combinedPercent: 30,
            overallCheckpointPercent: 25,
            nextLevel: ProgressionLevelDto.practice,
          ),
        ),
      );

      expect(
        outcome,
        const ProgressAssessed(
          ProgressAssessment(
            checkpoints: [
              Checkpoint(
                level: Level.candidate,
                status: CheckpointStatus.achieved,
                msaMet: true,
                methodMet: false,
              ),
            ],
            msaRelativePercent: 50,
            methodRelativePercent: 10,
            combinedPercent: 30,
            overallCheckpointPercent: 25,
            nextLevel: Level.practice,
          ),
        ),
      );
    });

    test('every progression level is recognised', () async {
      for (final (dto, level) in [
        (ProgressionLevelDto.candidate, Level.candidate),
        (ProgressionLevelDto.practice, Level.practice),
        (ProgressionLevelDto.youthService, Level.youthService),
        (ProgressionLevelDto.officialService, Level.officialService),
        (ProgressionLevelDto.officialized, Level.officialized),
      ]) {
        final ProgressAssessment assessment = await assessedWith(
          nextLevel: dto,
        );

        expect(assessment.nextLevel, level, reason: '$dto');
      }
    });

    test('the last level has no next level', () async {
      final ProgressAssessment assessment = await assessedWith(nextLevel: null);

      expect(assessment.nextLevel, isNull);
    });

    test('every checkpoint status is recognised', () async {
      for (final (dto, status) in [
        (CheckpointStatusDto.achieved, CheckpointStatus.achieved),
        (CheckpointStatusDto.readyForExam, CheckpointStatus.readyForExam),
        (CheckpointStatusDto.pending, CheckpointStatus.pending),
      ]) {
        final ProgressAssessment assessment = await assessedWith(
          checkpointStatus: dto,
        );

        expect(assessment.checkpoints.single.status, status, reason: '$dto');
      }
    });

    test('the reasons progress cannot be assessed are kept', () async {
      for (final (dto, outcome) in [
        (
          const AssessStudentProgressOutcomeDto.noInstrumentAssigned(),
          const NoInstrumentAssigned(),
        ),
        (
          const AssessStudentProgressOutcomeDto.notAMusician(),
          const NotAMusician(),
        ),
        (
          const AssessStudentProgressOutcomeDto.unknownLevel(
            rawLevel: 'EXÓTICO',
          ),
          const UnknownLevel('EXÓTICO'),
        ),
      ]) {
        expect(await progressAnswering(dto), outcome, reason: '$dto');
      }
    });

    test('a failure carries its reason and details', () async {
      final outcome = await progressAnswering(
        const AssessStudentProgressOutcomeDto.failure(
          report: ErrorReportDto(
            kind: ErrorKindDto.unknown,
            details: 'no published test requirements for AltoClarinet',
          ),
        ),
      );

      expect(
        outcome,
        const AssessStudentProgressFailed(
          ErrorReport(
            reason: ErrorReason.generic,
            details: 'no published test requirements for AltoClarinet',
          ),
        ),
      );
    });

    test('a thrown error is a generic failure naming the error', () async {
      final outcome = await RustProgress(
        assessStudentProgress: ({required studentId}) async =>
            throw StateError('bridge down'),
      ).assessStudentProgress(studentId: '500132');

      final report = (outcome as AssessStudentProgressFailed).report;
      expect(report.reason, ErrorReason.generic);
      expect(report.details, contains('bridge down'));
    });
  });
}

Future<AssessStudentProgressOutcome> progressAnswering(
  AssessStudentProgressOutcomeDto dto,
) =>
    RustProgress(assessStudentProgress: ({required studentId}) async => dto)
        .assessStudentProgress(studentId: '500132');

Future<ProgressAssessment> assessedWith({
  ProgressionLevelDto? nextLevel,
  CheckpointStatusDto checkpointStatus = CheckpointStatusDto.pending,
}) async {
  final outcome = await progressAnswering(
    AssessStudentProgressOutcomeDto.success(
      assessment: ProgressAssessmentDto(
        checkpoints: [
          CheckpointDto(
            level: ProgressionLevelDto.candidate,
            status: checkpointStatus,
            requirement: const RequirementStatusDto(
              msaMet: false,
              methodMet: false,
            ),
          ),
        ],
        msaRelativePercent: 0,
        methodRelativePercent: 0,
        combinedPercent: 0,
        overallCheckpointPercent: 0,
        nextLevel: nextLevel,
      ),
    ),
  );

  return (outcome as ProgressAssessed).assessment;
}

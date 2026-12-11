import 'package:sam_bridge/errors/infrastructure/error_report_mapper.dart';
import 'package:sam_bridge/errors/infrastructure/rust_call.dart';
import 'package:sam_bridge/lessons/use_cases/ports/assess_student_progress_use_case.dart';
import 'package:sam_bridge/musician_level/use_cases/ports/level.dart';
import 'package:sam_bridge/rust/api/progress.dart';

class RustProgress {
  final Future<AssessStudentProgressOutcomeDto> Function({
    required String studentId,
  })
  _assessStudentProgress;

  RustProgress({required this._assessStudentProgress});

  Future<AssessStudentProgressOutcome> assessStudentProgress({
    required String studentId,
  }) => callRust(
    () async => _outcome(await _assessStudentProgress(studentId: studentId)),
    whenThrown: AssessStudentProgressFailed.new,
  );

  static AssessStudentProgressOutcome _outcome(
    AssessStudentProgressOutcomeDto dto,
  ) => switch (dto) {
    AssessStudentProgressOutcomeDto_Success(:final assessment) =>
      ProgressAssessed(_assessment(assessment)),
    AssessStudentProgressOutcomeDto_NoInstrumentAssigned() =>
      const NoInstrumentAssigned(),
    AssessStudentProgressOutcomeDto_UnknownLevel(:final rawLevel) =>
      UnknownLevel(rawLevel),
    AssessStudentProgressOutcomeDto_NotAMusician() => const NotAMusician(),
    AssessStudentProgressOutcomeDto_Failure(:final report) =>
      AssessStudentProgressFailed(ErrorReportMapper.fromDto(report)),
  };

  static ProgressAssessment _assessment(ProgressAssessmentDto dto) =>
      ProgressAssessment(
        checkpoints: dto.checkpoints.map(_checkpoint).toList(),
        msaRelativePercent: dto.msaRelativePercent,
        methodRelativePercent: dto.methodRelativePercent,
        combinedPercent: dto.combinedPercent,
        overallCheckpointPercent: dto.overallCheckpointPercent,
        nextLevel: switch (dto.nextLevel) {
          final level? => _level(level),
          null => null,
        },
      );

  static Checkpoint _checkpoint(CheckpointDto dto) => Checkpoint(
    level: _level(dto.level),
    status: switch (dto.status) {
      CheckpointStatusDto.achieved => CheckpointStatus.achieved,
      CheckpointStatusDto.readyForExam => CheckpointStatus.readyForExam,
      CheckpointStatusDto.pending => CheckpointStatus.pending,
    },
    msaMet: dto.requirement.msaMet,
    methodMet: dto.requirement.methodMet,
  );

  static Level _level(ProgressionLevelDto level) => switch (level) {
    ProgressionLevelDto.candidate => Level.candidate,
    ProgressionLevelDto.practice => Level.practice,
    ProgressionLevelDto.youthService => Level.youthService,
    ProgressionLevelDto.officialService => Level.officialService,
    ProgressionLevelDto.officialized => Level.officialized,
  };
}

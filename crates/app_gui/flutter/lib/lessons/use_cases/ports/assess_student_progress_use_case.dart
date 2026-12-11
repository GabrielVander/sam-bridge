import 'package:equatable/equatable.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';
import 'package:sam_bridge/musician_level/use_cases/ports/level.dart';

typedef AssessStudentProgressUseCase =
    Future<AssessStudentProgressOutcome> Function({required String studentId});

sealed class AssessStudentProgressOutcome extends Equatable {
  const AssessStudentProgressOutcome();

  @override
  List<Object?> get props => [];
}

final class ProgressAssessed extends AssessStudentProgressOutcome {
  final ProgressAssessment assessment;

  const ProgressAssessed(this.assessment);

  @override
  List<Object?> get props => [assessment];
}

final class NoInstrumentAssigned extends AssessStudentProgressOutcome {
  const NoInstrumentAssigned();
}

final class UnknownLevel extends AssessStudentProgressOutcome {
  final String raw;

  const UnknownLevel(this.raw);

  @override
  List<Object?> get props => [raw];
}

final class NotAMusician extends AssessStudentProgressOutcome {
  const NotAMusician();
}

final class AssessStudentProgressFailed extends AssessStudentProgressOutcome {
  final ErrorReport report;

  const AssessStudentProgressFailed(this.report);

  @override
  List<Object?> get props => [report];
}

class ProgressAssessment extends Equatable {
  final List<Checkpoint> checkpoints;
  final double msaRelativePercent;
  final double methodRelativePercent;
  final double combinedPercent;
  final double overallCheckpointPercent;
  final Level? nextLevel;

  const ProgressAssessment({
    required this.checkpoints,
    required this.msaRelativePercent,
    required this.methodRelativePercent,
    required this.combinedPercent,
    required this.overallCheckpointPercent,
    this.nextLevel,
  });

  @override
  List<Object?> get props => [
    checkpoints,
    msaRelativePercent,
    methodRelativePercent,
    combinedPercent,
    overallCheckpointPercent,
    nextLevel,
  ];
}

class Checkpoint extends Equatable {
  final Level level;
  final CheckpointStatus status;
  final bool msaMet;
  final bool methodMet;

  const Checkpoint({
    required this.level,
    required this.status,
    required this.msaMet,
    required this.methodMet,
  });

  @override
  List<Object?> get props => [level, status, msaMet, methodMet];
}

enum CheckpointStatus { achieved, readyForExam, pending }

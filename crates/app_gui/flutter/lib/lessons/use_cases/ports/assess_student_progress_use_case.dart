import 'package:equatable/equatable.dart';
import 'package:sam_bridge/rust/errors/adapters/error_report.dart';
import 'package:sam_bridge/musician_level/use_cases/ports/level.dart';

typedef AssessStudentProgressUseCase =
    Future<AssessStudentProgressOutcome> Function({required String studentId});

sealed class AssessStudentProgressOutcome {
  const AssessStudentProgressOutcome();
}

final class ProgressAssessed extends AssessStudentProgressOutcome
    with Equatable {
  final ProgressAssessment assessment;

  const ProgressAssessed(this.assessment);

  @override
  List<Object?> get props => [assessment];
}

final class NoInstrumentAssigned extends AssessStudentProgressOutcome {
  const NoInstrumentAssigned();
}

final class UnknownLevel extends AssessStudentProgressOutcome with Equatable {
  final String raw;

  const UnknownLevel(this.raw);

  @override
  List<Object?> get props => [raw];
}

final class NotAMusician extends AssessStudentProgressOutcome {
  const NotAMusician();
}

final class AssessStudentProgressFailed extends AssessStudentProgressOutcome
    with Equatable {
  final ErrorReportDto report;

  const AssessStudentProgressFailed(this.report);

  @override
  List<Object?> get props => [report];
}

class ProgressAssessment extends Equatable {
  final List<Checkpoint> checkpoints;
  final double msaRelativePercent;
  final double methodRelativePercent;
  final Level? nextLevel;

  const ProgressAssessment({
    required this.checkpoints,
    required this.msaRelativePercent,
    required this.methodRelativePercent,
    this.nextLevel,
  });

  @override
  List<Object?> get props => [
    checkpoints,
    msaRelativePercent,
    methodRelativePercent,
    nextLevel,
  ];
}

class Checkpoint extends Equatable {
  final Level level;
  final CheckpointStatus status;

  const Checkpoint({required this.level, required this.status});

  @override
  List<Object?> get props => [level, status];
}

enum CheckpointStatus { achieved, readyForExam, pending }

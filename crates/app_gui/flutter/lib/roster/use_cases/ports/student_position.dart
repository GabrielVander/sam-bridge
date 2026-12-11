import 'package:equatable/equatable.dart';
import 'package:sam_bridge/musician_level/use_cases/ports/level.dart';

sealed class StudentPosition extends Equatable {
  const StudentPosition();

  @override
  List<Object?> get props => [];
}

final class LeveledPosition extends StudentPosition {
  final List<Level> levels;

  const LeveledPosition(this.levels);

  @override
  List<Object?> get props => [levels];
}

final class GemSecretaryPosition extends StudentPosition {
  const GemSecretaryPosition();
}

final class UnrecognizedPosition extends StudentPosition {
  final String raw;

  const UnrecognizedPosition(this.raw);

  @override
  List<Object?> get props => [raw];
}

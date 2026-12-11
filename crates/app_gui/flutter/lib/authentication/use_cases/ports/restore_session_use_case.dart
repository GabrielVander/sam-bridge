import 'package:equatable/equatable.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';

typedef RestoreSessionUseCase = Future<RestoreSessionOutcome> Function();

sealed class RestoreSessionOutcome extends Equatable {
  const RestoreSessionOutcome();

  @override
  List<Object?> get props => [];
}

final class SessionRestored extends RestoreSessionOutcome {
  const SessionRestored();
}

final class NoSessionToRestore extends RestoreSessionOutcome {
  const NoSessionToRestore();
}

final class RestoreSessionFailed extends RestoreSessionOutcome {
  final ErrorReport report;

  const RestoreSessionFailed(this.report);

  @override
  List<Object?> get props => [report];
}

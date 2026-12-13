import 'package:equatable/equatable.dart';
import 'package:sam_bridge/rust/errors/adapters/error_report.dart';

typedef RestoreSessionUseCase = Future<RestoreSessionOutcome> Function();

sealed class RestoreSessionOutcome {
  const RestoreSessionOutcome();
}

final class SessionRestored extends RestoreSessionOutcome {
  const SessionRestored();
}

final class NoSessionToRestore extends RestoreSessionOutcome {
  const NoSessionToRestore();
}

final class RestoreSessionFailed extends RestoreSessionOutcome with Equatable {
  final ErrorReportDto report;

  const RestoreSessionFailed(this.report);

  @override
  List<Object?> get props => [report];
}

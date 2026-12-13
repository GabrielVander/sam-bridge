import 'package:equatable/equatable.dart';
import 'package:sam_bridge/rust/errors/adapters/error_report.dart';

typedef LogoutUseCase = Future<LogoutOutcome> Function();

sealed class LogoutOutcome {
  const LogoutOutcome();
}

final class LoggedOut extends LogoutOutcome {
  const LoggedOut();
}

final class LogoutFailed extends LogoutOutcome with Equatable {
  final ErrorReportDto report;

  const LogoutFailed(this.report);

  @override
  List<Object?> get props => [report];
}

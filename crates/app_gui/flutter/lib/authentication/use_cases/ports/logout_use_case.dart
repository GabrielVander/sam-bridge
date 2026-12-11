import 'package:equatable/equatable.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';

typedef LogoutUseCase = Future<LogoutOutcome> Function();

sealed class LogoutOutcome extends Equatable {
  const LogoutOutcome();

  @override
  List<Object?> get props => [];
}

final class LoggedOut extends LogoutOutcome {
  const LoggedOut();
}

final class LogoutFailed extends LogoutOutcome {
  final ErrorReport report;

  const LogoutFailed(this.report);

  @override
  List<Object?> get props => [report];
}

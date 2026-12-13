import 'package:equatable/equatable.dart';
import 'package:sam_bridge/rust/errors/adapters/error_report.dart';

typedef LoginUseCase = Future<LoginOutcome> Function({
  required String email,
  required String password,
});

sealed class LoginOutcome {
  const LoginOutcome();
}

final class LoggedIn extends LoginOutcome {
  const LoggedIn();
}

final class LoggedInWithoutRemembering extends LoginOutcome with Equatable {
  final ErrorReportDto report;

  const LoggedInWithoutRemembering(this.report);

  @override
  List<Object?> get props => [report];
}

final class InvalidEmailOrPassword extends LoginOutcome {
  const InvalidEmailOrPassword();
}

final class LoginFailed extends LoginOutcome with Equatable {
  final ErrorReportDto report;

  const LoginFailed(this.report);

  @override
  List<Object?> get props => [report];
}

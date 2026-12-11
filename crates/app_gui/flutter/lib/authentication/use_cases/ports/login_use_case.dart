import 'package:equatable/equatable.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';

typedef LoginUseCase = Future<LoginOutcome> Function({
  required String email,
  required String password,
});

sealed class LoginOutcome extends Equatable {
  const LoginOutcome();

  @override
  List<Object?> get props => [];
}

final class LoggedIn extends LoginOutcome {
  const LoggedIn();
}

final class LoggedInWithoutRemembering extends LoginOutcome {
  final ErrorReport report;

  const LoggedInWithoutRemembering(this.report);

  @override
  List<Object?> get props => [report];
}

final class InvalidEmailOrPassword extends LoginOutcome {
  const InvalidEmailOrPassword();
}

final class LoginFailed extends LoginOutcome {
  final ErrorReport report;

  const LoginFailed(this.report);

  @override
  List<Object?> get props => [report];
}

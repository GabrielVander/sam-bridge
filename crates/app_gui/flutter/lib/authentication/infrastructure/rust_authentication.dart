import 'package:sam_bridge/authentication/use_cases/ports/login_use_case.dart';
import 'package:sam_bridge/authentication/use_cases/ports/logout_use_case.dart';
import 'package:sam_bridge/authentication/use_cases/ports/restore_session_use_case.dart';
import 'package:sam_bridge/errors/adapters/error_report_mapper.dart';
import 'package:sam_bridge/errors/infrastructure/rust_call.dart';
import 'package:sam_bridge/rust/api/authentication.dart';

class RustAuthentication {
  final Future<LoginOutcomeDto> Function({
    required String email,
    required String password,
  })
  _login;
  final Future<RestoreSessionOutcomeDto> Function() _restoreSession;
  final Future<LogoutOutcomeDto> Function() _logout;

  RustAuthentication({
    required this._login,
    required this._restoreSession,
    required this._logout,
  });

  Future<LoginOutcome> login({
    required String email,
    required String password,
  }) => callRust(
    () async => _loginOutcome(await _login(email: email, password: password)),
    whenThrown: LoginFailed.new,
  );

  Future<RestoreSessionOutcome> restoreSession() => callRust(
    () async => _restoreSessionOutcome(await _restoreSession()),
    whenThrown: RestoreSessionFailed.new,
  );

  Future<LogoutOutcome> logout() => callRust(
    () async => _logoutOutcome(await _logout()),
    whenThrown: LogoutFailed.new,
  );

  static LoginOutcome _loginOutcome(LoginOutcomeDto dto) => switch (dto) {
    LoginOutcomeDto_Successful() => const LoggedIn(),
    LoginOutcomeDto_SuccessfulWithoutRemembering(:final report) =>
      LoggedInWithoutRemembering(ErrorReportMapper.toViewModel(report)),
    LoginOutcomeDto_InvalidEmailOrPassword() => const InvalidEmailOrPassword(),
    LoginOutcomeDto_Failure(:final report) => LoginFailed(
      ErrorReportMapper.toViewModel(report),
    ),
  };

  static RestoreSessionOutcome _restoreSessionOutcome(
    RestoreSessionOutcomeDto dto,
  ) => switch (dto) {
    RestoreSessionOutcomeDto_Restored() => const SessionRestored(),
    RestoreSessionOutcomeDto_NotAvailable() => const NoSessionToRestore(),
    RestoreSessionOutcomeDto_Failure(:final report) => RestoreSessionFailed(
      ErrorReportMapper.toViewModel(report),
    ),
  };

  static LogoutOutcome _logoutOutcome(LogoutOutcomeDto dto) => switch (dto) {
    LogoutOutcomeDto_Successful() => const LoggedOut(),
    LogoutOutcomeDto_Failure(:final report) => LogoutFailed(
      ErrorReportMapper.toViewModel(report),
    ),
  };
}

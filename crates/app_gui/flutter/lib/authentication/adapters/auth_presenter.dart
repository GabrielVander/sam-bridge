import 'package:bloc_signals/bloc_signals.dart';
import 'package:equatable/equatable.dart';
import 'package:sam_bridge/authentication/use_cases/ports/login_use_case.dart';
import 'package:sam_bridge/authentication/use_cases/ports/logout_use_case.dart';
import 'package:sam_bridge/authentication/use_cases/ports/restore_session_use_case.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';
import 'package:sam_bridge/errors/adapters/error_report_mapper.dart';
import 'package:sam_bridge/rust/api/authentication.dart';
import 'package:sam_bridge/rust/api/error_report.dart';

class AuthPresenter extends CubitSignal<AuthState> {
  final LoginUseCase _loginUseCase;
  final RestoreSessionUseCase _restoreSessionUseCase;
  final LogoutUseCase _logoutUseCase;

  AuthPresenter({
    required this._loginUseCase,
    required this._restoreSessionUseCase,
    required this._logoutUseCase,
  }) : super(initialState: const AuthIdle());

  Future<void> restoreSession() async {
    emit(const AuthLoading());
    try {
      final RestoreSessionOutcomeDto outcome = await _restoreSessionUseCase();

      switch (outcome) {
        case RestoreSessionOutcomeDto_Restored():
          emit(const AuthSuccess());
        case RestoreSessionOutcomeDto_NotAvailable() ||
            RestoreSessionOutcomeDto_Failure():
          emit(const AuthIdle());
      }
    } catch (_) {
      // A failed restore must never block startup: fall back to the login form.
      emit(const AuthIdle());
    }
  }

  Future<void> submitLogin(String email, String password) async {
    if (email.isEmpty || password.isEmpty) {
      emit(const AuthMissingFields());
      return;
    }

    emit(const AuthLoading());
    try {
      final LoginOutcomeDto outcome = await _loginUseCase(
        email: email,
        password: password,
      );

      switch (outcome) {
        case LoginOutcomeDto_Successful():
          emit(const AuthSuccess());
        case LoginOutcomeDto_SuccessfulWithoutRemembering(:final report):
          emit(
            AuthSuccess(notRemembered: ErrorReportMapper.toViewModel(report)),
          );
        case LoginOutcomeDto_InvalidEmailOrPassword():
          emit(const AuthUnauthorized());
        case LoginOutcomeDto_Failure(:final report):
          emit(AuthFailure(ErrorReportMapper.toViewModel(report)));
      }
    } catch (error) {
      emit(AuthFailure(ErrorReportMapper.fromThrown(error)));
    }
  }

  Future<void> signOut() async {
    emit(const AuthLoading());

    try {
      final LogoutOutcomeDto outcome = await _logoutUseCase();

      switch (outcome) {
        case LogoutOutcomeDto_Successful():
          emit(const AuthIdle());
        case LogoutOutcomeDto_Failure(:final ErrorReportDto report):
          emit(AuthFailure(ErrorReportMapper.toViewModel(report)));
      }
    } catch (error) {
      emit(AuthFailure(ErrorReportMapper.fromThrown(error)));
    }
  }

  bool get isAuthenticated => stateValue.isSignedIn;

  Destination? redirectFor(Destination requested) =>
      switch ((isAuthenticated, requested)) {
        (true, Destination.login) => Destination.students,
        (false, Destination.students) => Destination.login,
        _ => null,
      };
}

enum Destination { login, settings, students }

sealed class AuthState extends Equatable {
  const AuthState();

  bool get isSignedIn => false;

  @override
  List<Object?> get props => [];
}

final class AuthIdle extends AuthState {
  const AuthIdle();
}

final class AuthLoading extends AuthState {
  const AuthLoading();
}

final class AuthSuccess extends AuthState {
  final ErrorReport? notRemembered;

  const AuthSuccess({this.notRemembered});

  @override
  bool get isSignedIn => true;

  @override
  List<Object?> get props => [notRemembered];
}

final class AuthMissingFields extends AuthState {
  const AuthMissingFields();
}

final class AuthUnauthorized extends AuthState {
  const AuthUnauthorized();
}

final class AuthFailure extends AuthState {
  final ErrorReport report;

  const AuthFailure(this.report);

  @override
  List<Object?> get props => [report];
}

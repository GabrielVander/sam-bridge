import 'package:bloc_signals/bloc_signals.dart';
import 'package:equatable/equatable.dart';
import 'package:sam_bridge/authentication/use_cases/ports/login_use_case.dart';
import 'package:sam_bridge/authentication/use_cases/ports/logout_use_case.dart';
import 'package:sam_bridge/authentication/use_cases/ports/restore_session_use_case.dart';
import 'package:sam_bridge/rust/errors/adapters/error_report.dart';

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

    switch (await _restoreSessionUseCase()) {
      case SessionRestored():
        emit(const AuthSuccess());
      case NoSessionToRestore() || RestoreSessionFailed():
        emit(const AuthIdle());
    }
  }

  Future<void> submitLogin(String email, String password) async {
    if (email.isEmpty || password.isEmpty) {
      emit(const AuthMissingFields());
      return;
    }

    emit(const AuthLoading());

    switch (await _loginUseCase(email: email, password: password)) {
      case LoggedIn():
        emit(const AuthSuccess());
      case LoggedInWithoutRemembering(:final report):
        emit(AuthSuccess(notRemembered: report));
      case InvalidEmailOrPassword():
        emit(const AuthUnauthorized());
      case LoginFailed(:final report):
        emit(AuthFailure(report));
    }
  }

  Future<void> signOut() async {
    emit(const AuthLoading());

    switch (await _logoutUseCase()) {
      case LoggedOut():
        emit(const AuthIdle());
      case LogoutFailed(:final report):
        emit(AuthFailure(report));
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
  final ErrorReportDto? notRemembered;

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
  final ErrorReportDto report;

  const AuthFailure(this.report);

  @override
  List<Object?> get props => [report];
}

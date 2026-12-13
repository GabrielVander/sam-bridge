import 'dart:async';

import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/authentication/adapters/auth_presenter.dart';
import 'package:sam_bridge/authentication/use_cases/ports/login_use_case.dart';
import 'package:sam_bridge/authentication/use_cases/ports/logout_use_case.dart';
import 'package:sam_bridge/authentication/use_cases/ports/restore_session_use_case.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_reason.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';

const _report = ErrorReport(
  reason: ErrorReason.localStorage,
  details: 'Permission denied',
);

void main() {
  test('nobody is signed in at first', () {
    final presenter = presenterWith();

    expect(presenter.stateValue, const AuthIdle());
    expect(presenter.isAuthenticated, isFalse);
  });

  group('restoring the session', () {
    test('is loading until SAM answers', () async {
      final answer = Completer<RestoreSessionOutcome>();
      final presenter = presenterWith(restoreSession: () => answer.future);

      final restoring = presenter.restoreSession();
      expect(presenter.stateValue, const AuthLoading());

      answer.complete(const SessionRestored());
      await restoring;
      expect(presenter.stateValue, const AuthSuccess());
    });

    test('signs the user in when it is restored', () async {
      final presenter = presenterWith(
        restoreSession: () async => const SessionRestored(),
      );

      await presenter.restoreSession();

      expect(presenter.isAuthenticated, isTrue);
    });

    test('leaves the user signed out when there is none to restore', () async {
      final presenter = presenterWith(
        restoreSession: () async => const NoSessionToRestore(),
      );

      await presenter.restoreSession();

      expect(presenter.stateValue, const AuthIdle());
    });

    test(
      'leaves the user signed out, without an error, when it fails',
      () async {
        final presenter = presenterWith(
          restoreSession: () async => const RestoreSessionFailed(_report),
        );

        await presenter.restoreSession();

        expect(presenter.stateValue, const AuthIdle());
      },
    );
  });

  group('signing in', () {
    test('needs both an email and a password', () async {
      final presenter = presenterWith(
        login: ({required email, required password}) async =>
            fail('nothing should be sent to SAM'),
      );

      for (final (email, password) in [
        ('', ''),
        ('user@example.com', ''),
        ('', 'secret'),
      ]) {
        await presenter.submitLogin(email, password);

        expect(presenter.stateValue, const AuthMissingFields());
      }
    });

    test('shows how SAM answered', () async {
      for (final (outcome, state) in [
        (const LoggedIn(), const AuthSuccess()),
        (
          const LoggedInWithoutRemembering(_report),
          const AuthSuccess(notRemembered: _report),
        ),
        (const InvalidEmailOrPassword(), const AuthUnauthorized()),
        (const LoginFailed(_report), const AuthFailure(_report)),
      ]) {
        final presenter = presenterWith(
          login: ({required email, required password}) async => outcome,
        );

        await presenter.submitLogin('user@example.com', 'secret');

        expect(presenter.stateValue, state, reason: '$outcome');
      }
    });

    test('works even when the login could not be remembered', () async {
      final presenter = presenterWith(
        login: ({required email, required password}) async =>
            const LoggedInWithoutRemembering(_report),
      );

      await presenter.submitLogin('user@example.com', 'secret');

      expect(presenter.isAuthenticated, isTrue);
    });
  });

  group('signing out', () {
    test('ends the session', () async {
      final presenter = await signedInPresenter();

      await presenter.signOut();

      expect(presenter.stateValue, const AuthIdle());
      expect(presenter.isAuthenticated, isFalse);
    });

    test('says why when it fails', () async {
      final presenter = await signedInPresenter(
        logout: () async => const LogoutFailed(_report),
      );

      await presenter.signOut();

      expect(presenter.stateValue, const AuthFailure(_report));
    });
  });

  group('access control', () {
    test('sends a signed-out user heading for the students to login', () {
      final presenter = presenterWith();

      expect(presenter.redirectFor(Destination.students), Destination.login);
    });

    test('lets a signed-out user reach login and settings', () {
      final presenter = presenterWith();

      expect(presenter.redirectFor(Destination.login), isNull);
      expect(presenter.redirectFor(Destination.settings), isNull);
    });

    test('sends a signed-in user heading for login to the students', () async {
      final presenter = await signedInPresenter();

      expect(presenter.redirectFor(Destination.login), Destination.students);
    });

    test('lets a signed-in user reach the students and settings', () async {
      final presenter = await signedInPresenter();

      expect(presenter.redirectFor(Destination.students), isNull);
      expect(presenter.redirectFor(Destination.settings), isNull);
    });
  });
}

Future<AuthPresenter> signedInPresenter({
  LogoutUseCase logout = _logOut,
}) async {
  final presenter = presenterWith(
    restoreSession: () async => const SessionRestored(),
    logout: logout,
  );
  await presenter.restoreSession();
  return presenter;
}

AuthPresenter presenterWith({
  LoginUseCase login = _logIn,
  RestoreSessionUseCase restoreSession = _findNoSession,
  LogoutUseCase logout = _logOut,
}) => AuthPresenter(
  loginUseCase: login,
  restoreSessionUseCase: restoreSession,
  logoutUseCase: logout,
);

Future<LoginOutcome> _logIn({
  required String email,
  required String password,
}) async => const LoggedIn();

Future<RestoreSessionOutcome> _findNoSession() async =>
    const NoSessionToRestore();

Future<LogoutOutcome> _logOut() async => const LoggedOut();

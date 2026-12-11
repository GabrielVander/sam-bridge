import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/authentication/adapters/auth_presenter.dart';
import 'package:sam_bridge/authentication/use_cases/ports/login_use_case.dart';
import 'package:sam_bridge/authentication/use_cases/ports/logout_use_case.dart';
import 'package:sam_bridge/authentication/use_cases/ports/restore_session_use_case.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_reason.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';

import '../../support/authentication.dart';
import '../../support/errors.dart';

void main() {
  group('AuthPresenter', () {
    test('starts idle', () {
      final presenter = buildPresenter();

      expect(presenter.stateValue, isA<AuthIdle>());
    });

    test(
      'restoreSession() transitions Idle -> Loading -> Success when restored',
      () async {
        final restore = pendingRestore();
        final presenter = buildPresenter(
          restoreSessionUseCase: () => restore.future,
        );

        final restoreFuture = presenter.restoreSession();
        expect(presenter.stateValue, isA<AuthLoading>());

        restore.complete(sessionRestored());
        await restoreFuture;

        expect(presenter.stateValue, isA<AuthSuccess>());
        expect(presenter.isAuthenticated, isTrue);
      },
    );

    test(
      'restoreSession() transitions Loading -> Idle when not available',
      () async {
        final presenter = buildPresenter(
          restoreSessionUseCase: () async => noSavedSession(),
        );

        await presenter.restoreSession();

        expect(presenter.stateValue, isA<AuthIdle>());
        expect(presenter.isAuthenticated, isFalse);
      },
    );

    test(
      'submitLogin() reports missing fields without calling the use case',
      () async {
        var called = false;
        final presenter = buildPresenter(
          loginUseCase: ({required email, required password}) async {
            called = true;
            return loggedIn();
          },
        );

        await presenter.submitLogin('', '');

        expect(presenter.stateValue, isA<AuthMissingFields>());
        expect(called, isFalse);
      },
    );

    test('submitLogin() transitions to Success on successful login', () async {
      final presenter = buildPresenter(
        loginUseCase: ({required email, required password}) async => loggedIn(),
      );

      await presenter.submitLogin('user@example.com', 'secret');

      expect(presenter.stateValue, isA<AuthSuccess>());
    });

    test(
      'submitLogin() succeeds but says why a login could not be remembered',
      () async {
        final presenter = buildPresenter(
          loginUseCase: ({required email, required password}) async =>
              loggedInWithoutRemembering(
                localStorageFailure('Permission denied'),
              ),
        );

        await presenter.submitLogin('user@example.com', 'secret');

        expect(
          presenter.stateValue,
          const AuthSuccess(
            notRemembered: ErrorReport(
              reason: ErrorReason.localStorage,
              details: 'Permission denied',
            ),
          ),
        );
        expect(presenter.isAuthenticated, isTrue);
      },
    );

    test(
      'submitLogin() transitions to Unauthorized on invalid credentials',
      () async {
        final presenter = buildPresenter(
          loginUseCase: ({required email, required password}) async =>
              loginRejected(),
        );

        await presenter.submitLogin('user@example.com', 'wrong');

        expect(presenter.stateValue, isA<AuthUnauthorized>());
      },
    );

    test(
      'submitLogin() transitions to Failure carrying the mapped error report',
      () async {
        final presenter = buildPresenter(
          loginUseCase: ({required email, required password}) async =>
              loginFailed(
                networkFailure("Request failed for operation 'authentication'"),
              ),
        );

        await presenter.submitLogin('user@example.com', 'secret');

        final state = presenter.stateValue;
        expect(state, isA<AuthFailure>());
        expect(
          (state as AuthFailure).report,
          const ErrorReport(
            reason: ErrorReason.network,
            details: "Request failed for operation 'authentication'",
          ),
        );
      },
    );

    test('submitLogin() reports a failure instead of hanging when the use case throws', () async {
      final presenter = buildPresenter(
        loginUseCase: ({required email, required password}) async =>
            throw StateError('bridge down'),
      );

      await presenter.submitLogin('user@example.com', 'secret');

      final state = presenter.stateValue;
      expect(state, isA<AuthFailure>());
      final report = (state as AuthFailure).report;
      expect(report.reason, ErrorReason.generic);
      expect(report.details, contains('bridge down'));
    });

    test(
      'restoreSession() falls back to the login form when restoring fails',
      () async {
        final presenter = buildPresenter(
          restoreSessionUseCase: () async =>
              restoreFailed(networkFailure('connection refused')),
        );

        await presenter.restoreSession();

        expect(presenter.stateValue, isA<AuthIdle>());
      },
    );

    test(
      'restoreSession() falls back to the login form when the use case throws',
      () async {
        final presenter = buildPresenter(
          restoreSessionUseCase: () async => throw StateError('bridge down'),
        );

        await presenter.restoreSession();

        expect(presenter.stateValue, isA<AuthIdle>());
      },
    );

    test('signOut() clears the session and returns to Idle', () async {
      var called = false;
      final presenter = buildPresenter(
        restoreSessionUseCase: () async => sessionRestored(),
        logoutUseCase: () async {
          called = true;
          return loggedOut();
        },
      );
      await presenter.restoreSession();
      expect(presenter.isAuthenticated, isTrue);

      await presenter.signOut();

      expect(called, isTrue);
      expect(presenter.stateValue, isA<AuthIdle>());
      expect(presenter.isAuthenticated, isFalse);
    });

    test(
      'signOut() signs out reporting a failure when the use case throws',
      () async {
        final presenter = buildPresenter(
          restoreSessionUseCase: () async => sessionRestored(),
          logoutUseCase: () async => throw StateError('bridge down'),
        );
        await presenter.restoreSession();

        await presenter.signOut();

        final state = presenter.stateValue;
        expect(state, isA<AuthFailure>());
        final report = (state as AuthFailure).report;
        expect(report.reason, ErrorReason.generic);
        expect(report.details, contains('bridge down'));
        expect(presenter.isAuthenticated, isFalse);
      },
    );
  });

  group('AuthPresenter.redirectFor', () {
    test('sends a signed-out user heading for the students to login', () {
      final presenter = buildPresenter();

      expect(presenter.redirectFor(Destination.students), Destination.login);
    });

    test('lets a signed-out user reach login and settings', () {
      final presenter = buildPresenter();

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

AuthPresenter buildPresenter({
  LoginUseCase? loginUseCase,
  RestoreSessionUseCase? restoreSessionUseCase,
  LogoutUseCase? logoutUseCase,
}) {
  return AuthPresenter(
    loginUseCase:
        loginUseCase ??
        ({required email, required password}) async => loggedIn(),
    restoreSessionUseCase:
        restoreSessionUseCase ?? () async => noSavedSession(),
    logoutUseCase: logoutUseCase ?? () async => loggedOut(),
  );
}

Future<AuthPresenter> signedInPresenter() async {
  final presenter = buildPresenter(
    restoreSessionUseCase: () async => sessionRestored(),
  );
  await presenter.restoreSession();
  return presenter;
}

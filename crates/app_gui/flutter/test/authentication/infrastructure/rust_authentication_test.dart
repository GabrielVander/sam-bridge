import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/authentication/infrastructure/rust_authentication.dart';
import 'package:sam_bridge/authentication/use_cases/ports/login_use_case.dart';
import 'package:sam_bridge/authentication/use_cases/ports/logout_use_case.dart';
import 'package:sam_bridge/authentication/use_cases/ports/restore_session_use_case.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_reason.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';
import 'package:sam_bridge/rust/api/authentication.dart';
import 'package:sam_bridge/rust/errors/adapters/error_report.dart';

const _details = "Request failed for operation 'authentication'";

void main() {
  group('RustAuthentication.login', () {
    test('hands the email and password to Rust', () async {
      final List<String> received = [];
      final authentication = bridge(
        login: ({required email, required password}) async {
          received.addAll([email, password]);
          return const LoginOutcomeDto.successful();
        },
      );

      await authentication.login(email: 'user@example.com', password: 'pw');

      expect(received, ['user@example.com', 'pw']);
    });

    test('a successful login is logged in', () async {
      final outcome = await loginAnswering(const LoginOutcomeDto.successful());

      expect(outcome, const LoggedIn());
    });

    test('a login that was not remembered says why', () async {
      final outcome = await loginAnswering(
        const LoginOutcomeDto.successfulWithoutRemembering(
          report: ErrorReportDto(
            kind: ErrorKindDto.localStorage,
            details: 'Permission denied',
          ),
        ),
      );

      expect(
        outcome,
        const LoggedInWithoutRemembering(
          ErrorReport(
            reason: ErrorReason.localStorage,
            details: 'Permission denied',
          ),
        ),
      );
    });

    test('rejected credentials are an invalid email or password', () async {
      final outcome = await loginAnswering(
        const LoginOutcomeDto.invalidEmailOrPassword(),
      );

      expect(outcome, const InvalidEmailOrPassword());
    });

    test('a failure carries its reason and details', () async {
      final outcome = await loginAnswering(
        const LoginOutcomeDto.failure(
          report: ErrorReportDto(kind: ErrorKindDto.network, details: _details),
        ),
      );

      expect(
        outcome,
        const LoginFailed(
          ErrorReport(reason: ErrorReason.network, details: _details),
        ),
      );
    });

    test('every error kind becomes its reason', () async {
      const Map<ErrorKindDto, ErrorReason> reasons = {
        ErrorKindDto.network: ErrorReason.network,
        ErrorKindDto.unexpectedResponse: ErrorReason.unexpectedResponse,
        ErrorKindDto.sessionExpired: ErrorReason.sessionExpired,
        ErrorKindDto.localStorage: ErrorReason.localStorage,
        ErrorKindDto.unknown: ErrorReason.generic,
      };

      for (final MapEntry(key: kind, value: reason) in reasons.entries) {
        final outcome = await loginAnswering(
          LoginOutcomeDto.failure(
            report: ErrorReportDto(kind: kind, details: _details),
          ),
        );

        expect(
          outcome,
          LoginFailed(ErrorReport(reason: reason, details: _details)),
          reason: '$kind',
        );
      }
    });

    test('a thrown error is a generic failure naming the error', () async {
      final authentication = bridge(
        login: ({required email, required password}) async =>
            throw StateError('bridge down'),
      );

      final outcome = await authentication.login(email: 'e', password: 'p');

      final report = (outcome as LoginFailed).report;
      expect(report.reason, ErrorReason.generic);
      expect(report.details, contains('bridge down'));
    });
  });

  group('RustAuthentication.restoreSession', () {
    test('a restored session is restored', () async {
      final outcome = await restoreAnswering(
        const RestoreSessionOutcomeDto.restored(),
      );

      expect(outcome, const SessionRestored());
    });

    test('no saved session is nothing to restore', () async {
      final outcome = await restoreAnswering(
        const RestoreSessionOutcomeDto.notAvailable(),
      );

      expect(outcome, const NoSessionToRestore());
    });

    test('a failure carries its reason and details', () async {
      final outcome = await restoreAnswering(
        const RestoreSessionOutcomeDto.failure(
          report: ErrorReportDto(
            kind: ErrorKindDto.sessionExpired,
            details: _details,
          ),
        ),
      );

      expect(
        outcome,
        const RestoreSessionFailed(
          ErrorReport(reason: ErrorReason.sessionExpired, details: _details),
        ),
      );
    });

    test('a thrown error is a generic failure', () async {
      final outcome = await bridge(
        restoreSession: () async => throw StateError('bridge down'),
      ).restoreSession();

      expect(
        (outcome as RestoreSessionFailed).report.reason,
        ErrorReason.generic,
      );
    });
  });

  group('RustAuthentication.logout', () {
    test('a successful logout is logged out', () async {
      final outcome = await bridge().logout();

      expect(outcome, const LoggedOut());
    });

    test('a failure carries its reason and details', () async {
      final outcome = await bridge(
        logout: () async => const LogoutOutcomeDto.failure(
          report: ErrorReportDto(
            kind: ErrorKindDto.localStorage,
            details: 'Permission denied',
          ),
        ),
      ).logout();

      expect(
        outcome,
        const LogoutFailed(
          ErrorReport(
            reason: ErrorReason.localStorage,
            details: 'Permission denied',
          ),
        ),
      );
    });

    test('a thrown error is a generic failure', () async {
      final outcome = await bridge(
        logout: () async => throw StateError('bridge down'),
      ).logout();

      expect((outcome as LogoutFailed).report.reason, ErrorReason.generic);
    });
  });
}

Future<LoginOutcome> loginAnswering(LoginOutcomeDto dto) =>
    bridge(login: ({required email, required password}) async => dto)
        .login(email: 'user@example.com', password: 'secret');

Future<RestoreSessionOutcome> restoreAnswering(RestoreSessionOutcomeDto dto) =>
    bridge(restoreSession: () async => dto).restoreSession();

RustAuthentication bridge({
  Future<LoginOutcomeDto> Function({
    required String email,
    required String password,
  })?
  login,
  Future<RestoreSessionOutcomeDto> Function()? restoreSession,
  Future<LogoutOutcomeDto> Function()? logout,
}) => RustAuthentication(
  login:
      login ??
      ({required email, required password}) async =>
          const LoginOutcomeDto.successful(),
  restoreSession:
      restoreSession ??
      () async => const RestoreSessionOutcomeDto.notAvailable(),
  logout: logout ?? () async => const LogoutOutcomeDto.successful(),
);

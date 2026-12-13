import 'package:sam_bridge/authentication/use_cases/ports/logout_use_case.dart';
import 'package:sam_bridge/authentication/use_cases/ports/restore_session_use_case.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_reason.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';
import 'package:bloc_signals_flutter/bloc_signals_flutter.dart';
import 'package:material_ui/material_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:sam_bridge/authentication/adapters/auth_presenter.dart';
import 'package:sam_bridge/authentication/use_cases/ports/login_use_case.dart';
import 'package:sam_bridge/authentication/infrastructure/login_screen.dart';

import '../../design_system/recorded_clipboard.dart';
import '../../l10n/localized_app.dart';

const _details = "Request failed for operation 'authentication'";

void main() {
  group('LoginScreen failure', () {
    testWidgets('expanding reveals the details without exposing the password', (
      tester,
    ) async {
      await pumpLogin(
        tester,
        login: loginAnswering(
          LoginFailed(
            ErrorReport(reason: ErrorReason.network, details: _details),
          ),
        ),
      );

      await tester.tap(find.text('Detalhes técnicos'));
      await tester.pumpAndSettle();

      expect(find.text(_details), findsOneWidget);
      expect(
        find.textContaining('hunter2-secret'),
        findsOneWidget,
        reason: 'only the password field may hold the password',
      );
    });
  });
  group('LoginScreen form', () {
    testWidgets('signing in successfully opens the list of students', (
      tester,
    ) async {
      final attempts = await pumpLoginForm(
        tester,
        login: loginAnswering(const LoggedIn()),
      );

      await tester.enterText(_emailField, 'user@example.com');
      await tester.enterText(_passwordField, 'hunter2');
      await tester.tap(find.text('Entrar'));
      await tester.pumpAndSettle();

      expect(attempts, [('user@example.com', 'hunter2')]);
      expect(find.text('lista de alunos aberta'), findsOneWidget);
    });

    testWidgets(
      'signing in without being remembered opens the students and says why',
      (tester) async {
        await signInWithoutBeingRemembered(tester);

        expect(find.text('lista de alunos aberta'), findsOneWidget);
        expect(
          find.text(
            'Você entrou, mas não foi possível lembrar o login neste '
            'dispositivo. Na próxima vez será preciso entrar de novo.',
          ),
          findsOneWidget,
        );
      },
    );

    testWidgets('the reason a login was not remembered can be copied', (
      tester,
    ) async {
      final copied = recordClipboard(tester);
      await signInWithoutBeingRemembered(tester);

      await tester.tap(find.text('Copiar detalhes'));
      await tester.pump();

      expect(copied(), 'Permission denied');
    });

    testWidgets('asks for both fields when one is missing', (tester) async {
      final attempts = await pumpLoginForm(tester);

      await tester.enterText(_emailField, 'user@example.com');
      await tester.tap(find.text('Entrar'));
      await tester.pumpAndSettle();

      expect(attempts, isEmpty);
      expect(find.text('Informe usuário e senha'), findsOneWidget);
    });

    testWidgets('pressing done on the password field signs in', (tester) async {
      final attempts = await pumpLoginForm(tester);

      await tester.enterText(_emailField, 'user@example.com');
      await tester.enterText(_passwordField, 'hunter2');
      await tester.testTextInput.receiveAction(TextInputAction.done);
      await tester.pumpAndSettle();

      expect(attempts, [('user@example.com', 'hunter2')]);
    });

    testWidgets('keeps the password hidden until asked to show it', (
      tester,
    ) async {
      await pumpLoginForm(tester);
      bool hidden() => tester.widget<TextField>(_passwordField).obscureText;
      expect(hidden(), isTrue);

      await tester.tap(find.byTooltip('Mostrar senha'));
      await tester.pumpAndSettle();
      expect(hidden(), isFalse);

      await tester.tap(find.byTooltip('Ocultar senha'));
      await tester.pumpAndSettle();
      expect(hidden(), isTrue);
    });
  });
}

Future<void> pumpLogin(
  WidgetTester tester, {
  required LoginUseCase login,
}) async {
  final presenter = AuthPresenter(
    loginUseCase: login,
    restoreSessionUseCase: () async => const NoSessionToRestore(),
    logoutUseCase: () async => const LoggedOut(),
  );

  await tester.pumpWidget(
    localizedApp(
      home: Scaffold(
        body: BlocSignalProvider<AuthPresenter>.value(
          value: presenter,
          child: const LoginScreen(),
        ),
      ),
    ),
  );

  await tester.enterText(_emailField, 'user@example.com');
  await tester.enterText(_passwordField, 'hunter2-secret');
  await tester.tap(find.text('Entrar'));
  await tester.pumpAndSettle();
}

Finder get _emailField => find.widgetWithText(TextField, 'Email');
Finder get _passwordField => find.widgetWithText(TextField, 'Senha');

Future<List<(String, String)>> pumpLoginForm(
  WidgetTester tester, {
  LoginUseCase? login,
}) async {
  final attempts = <(String, String)>[];
  final LoginUseCase answer =
      login ?? loginAnswering(const InvalidEmailOrPassword());
  final presenter = AuthPresenter(
    loginUseCase: ({required email, required password}) {
      attempts.add((email, password));
      return answer(email: email, password: password);
    },
    restoreSessionUseCase: () async => const NoSessionToRestore(),
    logoutUseCase: () async => const LoggedOut(),
  );
  final router = GoRouter(
    initialLocation: '/login',
    routes: [
      GoRoute(
        path: '/login',
        builder: (_, _) => const Scaffold(body: LoginScreen()),
      ),
      GoRoute(
        path: '/students',
        builder: (_, _) => const Scaffold(body: Text('lista de alunos aberta')),
      ),
    ],
  );

  await tester.pumpWidget(
    BlocSignalProvider<AuthPresenter>.value(
      value: presenter,
      child: localizedRouterApp(router),
    ),
  );
  return attempts;
}

Future<void> signInWithoutBeingRemembered(WidgetTester tester) async {
  await pumpLoginForm(
    tester,
    login: loginAnswering(
      LoggedInWithoutRemembering(
        ErrorReport(
          reason: ErrorReason.localStorage,
          details: 'Permission denied',
        ),
      ),
    ),
  );

  await tester.enterText(_emailField, 'user@example.com');
  await tester.enterText(_passwordField, 'hunter2');
  await tester.tap(find.text('Entrar'));
  await tester.pumpAndSettle();
}

LoginUseCase loginAnswering(LoginOutcome outcome) =>
    ({required email, required password}) async => outcome;

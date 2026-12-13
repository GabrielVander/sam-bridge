import 'package:bloc_signals_flutter/bloc_signals_flutter.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';
import 'package:sam_bridge/authentication/adapters/auth_presenter.dart';
import 'package:sam_bridge/authentication/infrastructure/login_screen.dart';
import 'package:sam_bridge/authentication/use_cases/ports/login_use_case.dart';
import 'package:sam_bridge/authentication/use_cases/ports/logout_use_case.dart';
import 'package:sam_bridge/authentication/use_cases/ports/restore_session_use_case.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_reason.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';

import '../../design_system/recorded_clipboard.dart';
import '../../l10n/localized_app.dart';

void main() {
  testWidgets('signing in opens the list of students', (tester) async {
    final attempts = await pumpLoginForm(tester, login: const LoggedIn());

    await signIn(tester, email: 'user@example.com', password: 'hunter2');

    expect(attempts, [('user@example.com', 'hunter2')]);
    expect(studentsPage, findsOneWidget);
  });

  testWidgets('pressing done on the password field signs in', (tester) async {
    final attempts = await pumpLoginForm(tester);

    await tester.enterText(_emailField, 'user@example.com');
    await tester.enterText(_passwordField, 'hunter2');
    await tester.testTextInput.receiveAction(TextInputAction.done);
    await tester.pumpAndSettle();

    expect(attempts, [('user@example.com', 'hunter2')]);
  });

  testWidgets('asks for both fields when one is missing', (tester) async {
    await pumpLoginForm(tester);

    await signIn(tester, password: '');

    expect(find.text('Informe usuário e senha'), findsOneWidget);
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

  testWidgets('the details of a failure do not expose the password', (
    tester,
  ) async {
    const details = "Request failed for operation 'authentication'";
    await pumpLoginForm(
      tester,
      login: const LoginFailed(
        ErrorReport(reason: ErrorReason.network, details: details),
      ),
    );

    await signIn(tester, password: 'hunter2');
    await tester.enterText(_passwordField, '');
    await tester.tap(find.text('Detalhes técnicos'));
    await tester.pumpAndSettle();

    expect(find.text(details), findsOneWidget);
    expect(find.textContaining('hunter2'), findsNothing);
  });

  group('signing in without being remembered', () {
    const notRemembered = LoggedInWithoutRemembering(
      ErrorReport(
        reason: ErrorReason.localStorage,
        details: 'Permission denied',
      ),
    );

    testWidgets('opens the students and says so', (tester) async {
      await pumpLoginForm(tester, login: notRemembered);

      await signIn(tester);

      expect(studentsPage, findsOneWidget);
      expect(
        find.text(
          'Você entrou, mas não foi possível lembrar o login neste '
          'dispositivo. Na próxima vez será preciso entrar de novo.',
        ),
        findsOneWidget,
      );
    });

    testWidgets('lets the user copy the reason', (tester) async {
      final copied = recordClipboard(tester);
      await pumpLoginForm(tester, login: notRemembered);
      await signIn(tester);

      await tester.tap(find.text('Copiar detalhes'));
      await tester.pump();

      expect(copied(), 'Permission denied');
    });
  });
}

/// Returns the email and password of every login sent to SAM.
Future<List<(String, String)>> pumpLoginForm(
  WidgetTester tester, {
  LoginOutcome login = const InvalidEmailOrPassword(),
}) async {
  final attempts = <(String, String)>[];
  final presenter = AuthPresenter(
    loginUseCase: ({required email, required password}) async {
      attempts.add((email, password));
      return login;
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

Future<void> signIn(
  WidgetTester tester, {
  String email = 'user@example.com',
  String password = 'hunter2',
}) async {
  await tester.enterText(_emailField, email);
  await tester.enterText(_passwordField, password);
  await tester.tap(find.text('Entrar'));
  await tester.pumpAndSettle();
}

Finder get _emailField => find.widgetWithText(TextField, 'Email');

Finder get _passwordField => find.widgetWithText(TextField, 'Senha');

Finder get studentsPage => find.text('lista de alunos aberta');

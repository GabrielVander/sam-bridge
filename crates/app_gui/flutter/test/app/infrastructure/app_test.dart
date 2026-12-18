import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';
import 'package:sam_bridge/rust/authentication/adapters/auth_state.dart';
import 'package:sam_bridge/app/infrastructure/main_screen.dart';
import 'package:sam_bridge/rust/errors/adapters/error_report.dart';

import '../fake_app.dart';

void main() {
  group('starting the app', () {
    testWidgets('shows the login form when there is no saved session', (
      tester,
    ) async {
      await pumpApp(tester, composeFakeApp());

      expect(loginForm, findsOneWidget);
      expect(studentsList, findsNothing);
    });

    testWidgets('goes straight to the students when the session is restored', (
      tester,
    ) async {
      await pumpApp(tester, composeFakeApp(shown: const AuthState.signedIn()));

      expect(studentsList, findsOneWidget);
      expect(loginForm, findsNothing);
    });

    testWidgets('shows the app name', (tester) async {
      await pumpApp(tester, composeFakeApp());

      expect(find.text('SAM Bridge'), findsOneWidget);
    });

    testWidgets('uses the dark theme', (tester) async {
      await pumpApp(tester, composeFakeApp());

      final theme = Theme.of(tester.element(find.byType(MainScreen)));
      expect(theme.brightness, Brightness.dark);
    });
  });

  group('language', () {
    testWidgets('speaks English when the OS is in English', (tester) async {
      await pumpApp(
        tester,
        composeFakeApp(),
        osLocale: const Locale('en', 'US'),
      );

      expect(englishLoginForm, findsOneWidget);
    });

    testWidgets('speaks Portuguese for any Portuguese-speaking OS', (
      tester,
    ) async {
      await pumpApp(
        tester,
        composeFakeApp(),
        osLocale: const Locale('pt', 'PT'),
      );

      expect(loginForm, findsOneWidget);
    });

    testWidgets('speaks the language the user chose over the OS one', (
      tester,
    ) async {
      await pumpApp(tester, composeFakeApp(rememberedLanguage: 'en'));

      expect(englishLoginForm, findsOneWidget);
    });

    testWidgets('falls back to English for a language it does not speak', (
      tester,
    ) async {
      await pumpApp(
        tester,
        composeFakeApp(),
        osLocale: const Locale('fr', 'FR'),
      );

      expect(englishLoginForm, findsOneWidget);
    });
  });

  group('signing in', () {
    testWidgets('leads to the list of students', (tester) async {
      await pumpApp(tester, composeFakeApp());

      await signIn(tester);

      expect(studentsList, findsOneWidget);
      expect(loginForm, findsNothing);
    });

    testWidgets('stays on the form when the credentials are rejected', (
      tester,
    ) async {
      await pumpApp(
        tester,
        composeFakeApp(afterLogin: const AuthState.unauthorized()),
      );

      await signIn(tester);

      expect(find.text('Usuário ou senha inválido(a)'), findsOneWidget);
      expect(studentsList, findsNothing);
    });
  });

  group('access control', () {
    testWidgets('signed-out visitors are sent to the login form', (
      tester,
    ) async {
      await pumpApp(tester, composeFakeApp());

      routerOf(tester).go('/students');
      await tester.pumpAndSettle();

      expect(loginForm, findsOneWidget);
    });

    testWidgets('signed-in users are kept away from the login form', (
      tester,
    ) async {
      await pumpApp(tester, composeFakeApp(shown: const AuthState.signedIn()));

      routerOf(tester).go('/login');
      await tester.pumpAndSettle();

      expect(loginForm, findsNothing);
      expect(studentsList, findsOneWidget);
    });

    testWidgets('a session that ends while the students are shown leads to the '
        'login form', (tester) async {
      final app = composeFakeApp(shown: const AuthState.signedIn());
      await pumpApp(tester, app);

      await app.authPresenter.rust.signOut();
      await tester.pumpAndSettle();

      expect(loginForm, findsOneWidget);
      expect(studentsList, findsNothing);
    });
  });

  group('signing out', () {
    testWidgets('is not offered in the title bar', (tester) async {
      await pumpApp(tester, composeFakeApp(shown: const AuthState.signedIn()));

      expect(find.byTooltip('Sair'), findsNothing);
    });

    testWidgets(
      'tells the user when the saved credentials could not be removed',
      (tester) async {
        await pumpApp(
          tester,
          composeFakeApp(
            shown: const AuthState.signedIn(),
            afterSignOut: const AuthState.failure(
              report: ErrorReportDto(
                kind: ErrorKindDto.localStorage,
                details:
                    'Unable to remove the credential file: Permission denied',
              ),
            ),
          ),
        );

        await signOut(tester);
        await tester.tap(find.text('Detalhes técnicos'));
        await tester.pumpAndSettle();

        expect(loginForm, findsOneWidget);
        expect(
          find.text(
            'Não foi possível acessar os dados salvos neste dispositivo.',
          ),
          findsOneWidget,
        );
        expect(
          find.text('Unable to remove the credential file: Permission denied'),
          findsOneWidget,
        );
      },
    );
  });

  group('opening a student', () {
    testWidgets('shows their page and can return to the list', (tester) async {
      await pumpApp(tester, composeFakeApp(shown: const AuthState.signedIn()));

      await tester.tap(find.text('Jane Doe'));
      await tester.pumpAndSettle();

      expect(find.text('Lista de alunos'), findsOneWidget);
      expect(find.text('Jane Doe'), findsOneWidget);
      expect(find.byTooltip('Voltar'), findsOneWidget);

      await tester.tap(find.byTooltip('Voltar'));
      await tester.pumpAndSettle();

      expect(find.byTooltip('Voltar'), findsNothing);
      expect(find.text('Jane Doe'), findsOneWidget);
    });
  });

  group('opening the test request of a student', () {
    testWidgets('shows it and can return to the student', (tester) async {
      await pumpApp(tester, composeFakeApp(shown: const AuthState.signedIn()));
      await tester.tap(find.text('Jane Doe'));
      await tester.pumpAndSettle();

      await tester.tap(find.text('Pedido de teste'));
      await tester.pumpAndSettle();

      expect(find.text('Imprimir'), findsOneWidget);

      await tester.tap(find.byTooltip('Voltar'));
      await tester.pumpAndSettle();

      expect(find.text('Lista de alunos'), findsOneWidget);
      expect(find.text('Imprimir'), findsNothing);
    });
  });
  testWidgets('closing the app releases everything it was following', (
    tester,
  ) async {
    final unreleased = trackUnreleasedNotifiers();
    await pumpApp(tester, composeFakeApp());

    await tester.pumpWidget(const SizedBox.shrink());

    expect(unreleased, isEmpty);
  });
}

/// Leaves out value notifiers: Flutter's own routes never dispose theirs.
Set<ChangeNotifier> trackUnreleasedNotifiers() {
  final unreleased = Set<ChangeNotifier>.identity();
  void track(ObjectEvent event) {
    final Object notifier = event.object;
    if (notifier is! ChangeNotifier || notifier is ValueNotifier) return;
    if (event is ObjectCreated) unreleased.add(notifier);
    if (event is ObjectDisposed) unreleased.remove(notifier);
  }

  FlutterMemoryAllocations.instance.addListener(track);
  addTearDown(() => FlutterMemoryAllocations.instance.removeListener(track));
  return unreleased;
}

Finder get englishLoginForm => find.text('Sign in with your SAM account');

Future<void> signIn(WidgetTester tester) async {
  await tester.enterText(_emailField, 'user@example.com');
  await tester.enterText(_passwordField, 'hunter2');
  await tester.tap(find.text('Entrar'));
  await tester.pumpAndSettle();
}

Finder get _emailField => find.widgetWithText(TextField, 'Email');
Finder get _passwordField => find.widgetWithText(TextField, 'Senha');

GoRouter routerOf(WidgetTester tester) =>
    GoRouter.of(tester.element(find.byType(MainScreen)));

Future<void> signOut(WidgetTester tester) async {
  await openSettings(tester);
  await tester.tap(find.text('Sair'));
  await tester.pumpAndSettle();
}

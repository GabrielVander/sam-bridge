import 'dart:async';

import 'package:bloc_signals_flutter/bloc_signals_flutter.dart';
import 'package:material_ui/material_ui.dart';
import 'package:go_router/go_router.dart';
import 'package:sam_bridge/app/infrastructure/main_screen.dart';
import 'package:sam_bridge/authentication/adapters/auth_presenter.dart';
import 'package:sam_bridge/authentication/infrastructure/login_screen.dart';
import 'package:sam_bridge/lessons/infrastructure/student_screen.dart';
import 'package:sam_bridge/roster/infrastructure/students_screen.dart';
import 'package:sam_bridge/settings/infrastructure/settings_screen.dart';
import 'package:sam_bridge/window/adapters/window_controls.dart';

GoRouter buildRouter({
  required String appVersion,
  required WindowControls? windowControls,
  required AuthPresenter authPresenter,
}) {
  return GoRouter(
    navigatorKey: GlobalKey<NavigatorState>(),
    initialLocation: authPresenter.isAuthenticated
        ? Routes.students
        : Routes.login,
    refreshListenable: PresenterRefreshListenable(authPresenter.stream),
    redirect: (BuildContext context, GoRouterState state) => _pathOf(
      authPresenter.redirectFor(_destinationOf(state.matchedLocation)),
    ),
    routes: [
      ShellRoute(
        builder: (BuildContext context, GoRouterState state, Widget child) =>
            MainScreen(
              windowControls: windowControls,
              offersSettings: state.uri.path != Routes.settings,
              child: child,
            ),
        routes: [
          GoRoute(
            path: Routes.login,
            builder: (BuildContext _, GoRouterState _) => const LoginScreen(),
          ),
          GoRoute(
            path: Routes.settings,
            builder: (BuildContext _, GoRouterState _) =>
                SettingsScreen(versionDisplay: appVersion),
          ),
          GoRoute(
            path: Routes.students,
            builder: (BuildContext _, GoRouterState _) =>
                const StudentsScreen(),
            routes: [
              GoRoute(
                path: ':studentId',
                builder: (BuildContext _, GoRouterState state) => StudentScreen(
                  studentId: state.pathParameters['studentId']!,
                  studentName: state.extra as String?,
                ),
              ),
            ],
          ),
        ],
      ),
    ],
  );
}

Destination _destinationOf(String location) => switch (location) {
  Routes.login => Destination.login,
  Routes.settings => Destination.settings,
  _ => Destination.students,
};

String? _pathOf(Destination? destination) => switch (destination) {
  Destination.login => Routes.login,
  Destination.settings => Routes.settings,
  Destination.students => Routes.students,
  null => null,
};

abstract final class Routes {
  static const String login = '/login';
  static const String students = '/students';
  static const String settings = '/settings';

  static String student(String id) => '$students/$id';
}

class PresenterRefreshListenable extends ChangeNotifier {
  StreamSubscription<dynamic>? _subscription;

  PresenterRefreshListenable(Stream<dynamic> stream) {
    _subscription = stream.listen((_) => notifyListeners());
  }

  @override
  void dispose() {
    unawaited(_subscription?.cancel());
    super.dispose();
  }
}

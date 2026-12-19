import 'package:material_ui/material_ui.dart';
import 'package:go_router/go_router.dart';
import 'package:sam_bridge/app/adapters/route_guard.dart';
import 'package:sam_bridge/app/infrastructure/main_screen.dart';
import 'package:sam_bridge/authentication/infrastructure/auth_presenter.dart';
import 'package:sam_bridge/authentication/infrastructure/login_screen.dart';
import 'package:sam_bridge/lessons/infrastructure/student_screen.dart';
import 'package:sam_bridge/roster/infrastructure/students_screen.dart';
import 'package:sam_bridge/settings/infrastructure/settings_screen.dart';
import 'package:sam_bridge/test_request/infrastructure/test_request_screen.dart';
import 'package:sam_bridge/test_request/adapters/gateways/document_outlet.dart';
import 'package:sam_bridge/window/adapters/window_controls.dart';

GoRouter buildRouter({
  required String appVersion,
  required WindowControls? windowControls,
  required AuthPresenter authPresenter,
  required DocumentOutletGateway documentOutlet,
}) {
  return GoRouter(
    navigatorKey: GlobalKey<NavigatorState>(),
    initialLocation: authPresenter.stateValue.isSignedIn
        ? Routes.students
        : Routes.login,
    redirect: (BuildContext context, GoRouterState state) => _pathOf(
      redirectFor(
        _destinationOf(state.matchedLocation),
        isSignedIn: authPresenter.stateValue.isSignedIn,
      ),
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
                routes: [
                  GoRoute(
                    path: 'test-request',
                    builder: (BuildContext _, GoRouterState state) =>
                        TestRequestScreen(
                          studentId: state.pathParameters['studentId']!,
                          outlet: documentOutlet,
                        ),
                  ),
                ],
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

  static String testRequest(String studentId) =>
      '${student(studentId)}/test-request';
}

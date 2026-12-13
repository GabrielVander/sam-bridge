import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:sam_bridge/app/infrastructure/app.dart';
import 'package:sam_bridge/authentication/infrastructure/auth_presenter.dart';
import 'package:sam_bridge/lessons/adapters/lessons_presenter.dart';
import 'package:sam_bridge/lessons/use_cases/ports/assess_student_progress_use_case.dart';
import 'package:sam_bridge/lessons/use_cases/ports/retrieve_student_lessons_use_case.dart';
import 'package:sam_bridge/roster/adapters/students_presenter.dart';
import 'package:sam_bridge/roster/use_cases/ports/retrieve_students_use_case.dart';
import 'package:sam_bridge/rust/authentication/adapters/auth_state.dart';
import 'package:sam_bridge/settings/adapters/settings_presenter.dart';
import 'package:sam_bridge/settings/infrastructure/app_locale.dart';
import 'package:sam_bridge/window/adapters/window_controls.dart';

import '../authentication/fake_auth_bridge.dart';
import '../l10n/localized_app.dart';
import '../roster/roster_screen.dart';

Finder get loginForm => find.text('Entre com seu usuário SAM');

Finder get studentsList => find.text('Jane Doe');

SamSiteApp composeFakeApp({
  AuthState shown = const AuthState.signedOut(),
  AuthState afterLogin = const AuthState.signedIn(),
  AuthState afterSignOut = const AuthState.signedOut(),
  String versionDisplay = 'v1.0.0+1',
  String? rememberedLanguage,
  WindowControls? windowControls,
}) {
  final AuthPresenter authPresenter = authPresenterOver(
    FakeAuthBridge(
      shown: shown,
      afterLogin: afterLogin,
      afterSignOut: afterSignOut,
    ),
  );
  final StudentsPresenter studentsPresenter = StudentsPresenter(
    retrieveStudents: () async =>
        StudentsRetrieved([studentSummary(id: '500132', name: 'Jane Doe')]),
  );
  final LessonsPresenter lessonsPresenter = LessonsPresenter(
    retrieveStudentLessons: ({required studentId}) async =>
        const LessonsRetrieved(StudentLessons()),
    assessStudentProgress: ({required studentId}) async =>
        const NoInstrumentAssigned(),
  );

  return SamSiteApp(
    versionDisplay: versionDisplay,
    authPresenter: authPresenter,
    studentsPresenter: studentsPresenter,
    lessonsPresenter: lessonsPresenter,
    settingsPresenter: SettingsPresenter(
      spokenLanguageCodes: spokenLanguageCodes,
      rememberedLanguage: rememberedLanguage,
    ),
    windowControls: windowControls,
  );
}

Future<void> openSettings(WidgetTester tester) async {
  await tester.tap(find.byTooltip('Configurações'));
  await tester.pumpAndSettle();
}

Future<void> pumpApp(
  WidgetTester tester,
  SamSiteApp app, {
  Locale osLocale = brazilianPortuguese,
}) async {
  setOsLocale(tester, osLocale);
  await tester.pumpWidget(app);
  await tester.pumpAndSettle();
}

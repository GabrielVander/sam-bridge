import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/app/infrastructure/app.dart';
import 'package:sam_bridge/authentication/adapters/auth_presenter.dart';
import 'package:sam_bridge/authentication/use_cases/ports/login_use_case.dart';
import 'package:sam_bridge/authentication/use_cases/ports/logout_use_case.dart';
import 'package:sam_bridge/authentication/use_cases/ports/restore_session_use_case.dart';
import 'package:sam_bridge/lessons/adapters/lessons_presenter.dart';
import 'package:sam_bridge/roster/adapters/students_presenter.dart';
import 'package:sam_bridge/rust/api/lessons.dart';
import 'package:sam_bridge/rust/api/progress.dart';
import 'package:sam_bridge/rust/api/roster.dart';
import 'package:sam_bridge/settings/adapters/settings_presenter.dart';
import 'package:sam_bridge/settings/infrastructure/app_locale.dart';
import 'package:sam_bridge/window/adapters/window_controls.dart';

import 'localization.dart';
import 'roster.dart';

Future<SamSiteApp> composeFakeApp({
  RestoreSessionOutcome restoreSession = const NoSessionToRestore(),
  LoginOutcome login = const LoggedIn(),
  LogoutOutcome logout = const LoggedOut(),
  List<StudentSummaryDto>? students,
  String versionDisplay = 'v1.0.0+1',
  String? rememberedLanguage,
  WindowControls? windowControls,
}) async {
  final AuthPresenter authPresenter = AuthPresenter(
    loginUseCase: ({required email, required password}) async => login,
    restoreSessionUseCase: () async => restoreSession,
    logoutUseCase: () async => logout,
  );
  final StudentsPresenter studentsPresenter = StudentsPresenter(
    retrieveStudents: () async =>
        RetrieveAllAvailableStudentsOutcomeDto.success(
          students:
              students ?? [studentSummary(id: '500132', name: 'Jane Doe')],
        ),
  );
  final LessonsPresenter lessonsPresenter = LessonsPresenter(
    retrieveStudentLessons: ({required studentId}) async =>
        const RetrieveStudentLessonsOutcomeDto.success(
          lessons: StudentLessonsDto(msa: [], method: []),
        ),
    assessStudentProgress: ({required studentId}) async =>
        const AssessStudentProgressOutcomeDto.noInstrumentAssigned(),
  );

  await authPresenter.restoreSession();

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

Future<void> pumpApp(
  WidgetTester tester,
  SamSiteApp app, {
  Locale osLocale = brazilianPortuguese,
}) async {
  setOsLocale(tester, osLocale);
  await tester.pumpWidget(app);
  await tester.pumpAndSettle();
}

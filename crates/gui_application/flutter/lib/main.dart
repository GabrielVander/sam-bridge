import 'package:flutter/material.dart';
import 'package:sam_bridge/app/app.dart';
import 'package:sam_bridge/app/startup_failure_app.dart';
import 'package:sam_bridge/app/version.dart';
import 'package:sam_bridge/authentication/adapters/auth_presenter.dart';
import 'package:sam_bridge/errors/adapters/error_report_mapper.dart';
import 'package:sam_bridge/evaluation_form/adapters/evaluation_form_presenter.dart';
import 'package:sam_bridge/lessons/adapters/lessons_presenter.dart';
import 'package:sam_bridge/roster/adapters/students_presenter.dart';
import 'package:sam_bridge/rust/api.dart';
import 'package:sam_bridge/rust/api/error_report.dart';
import 'package:sam_bridge/rust/frb_generated.dart';
import 'package:sam_bridge/settings/adapters/settings_presenter.dart';
import 'package:sam_bridge/window/desktop_window.dart'
    if (dart.library.js_interop) 'package:sam_bridge/window/desktop_window_web.dart';
import 'package:file_picker/file_picker.dart';
import 'package:package_info_plus/package_info_plus.dart';
import 'package:path_provider/path_provider.dart';
import 'package:sam_bridge/window/window_controls.dart';
import 'package:shared_preferences/shared_preferences.dart';

const String _chosenLocationsKey = 'roster.chosenLocations';
const String _languageKey = 'settings.language';

Future<void> main() async {
  await RustLib.init();
  WidgetsFlutterBinding.ensureInitialized();

  final PackageInfo packageInfo = await PackageInfo.fromPlatform();
  final SharedPreferencesWithCache preferences =
      await SharedPreferencesWithCache.create(
        cacheOptions: const SharedPreferencesWithCacheOptions(
          allowList: {_chosenLocationsKey, _languageKey},
        ),
      );

  await _start(
    dataDirectory: (await getApplicationSupportDirectory()).path,
    versionDisplay: formatVersion(
      version: packageInfo.version,
      buildNumber: packageInfo.buildNumber,
    ),
    windowControls: await frameDesktopWindow(),
    preferences: preferences,
    settingsPresenter: SettingsPresenter(
      rememberedLanguage: preferences.getString(_languageKey),
      rememberLanguage: (languageCode) => languageCode == null
          ? preferences.remove(_languageKey)
          : preferences.setString(_languageKey, languageCode),
    ),
  );
}

Future<void> _start({
  required String dataDirectory,
  required String versionDisplay,
  required WindowControls? windowControls,
  required SharedPreferencesWithCache preferences,
  required SettingsPresenter settingsPresenter,
}) async {
  final ApplicationFacade application;

  try {
    application = await buildMainApplication(dataDirectory: dataDirectory);
  } on ErrorReportDto catch (report) {
    runApp(
      StartupFailureApp(
        report: ErrorReportMapper.toViewModel(report),
        onRetry: () => _start(
          dataDirectory: dataDirectory,
          versionDisplay: versionDisplay,
          windowControls: windowControls,
          preferences: preferences,
          settingsPresenter: settingsPresenter,
        ),
        windowControls: windowControls,
        locale: settingsPresenter.stateValue.appLocale,
      ),
    );

    return;
  }

  final AuthPresenter authPresenter = AuthPresenter(
    loginUseCase: application.login,
    restoreSessionUseCase: application.restoreSession,
    logoutUseCase: application.logout,
  );
  final StudentsPresenter studentsPresenter = StudentsPresenter(
    retrieveStudents: application.retrieveAllAvailableStudents,
    rememberedLocations: {...?preferences.getStringList(_chosenLocationsKey)},
    rememberLocations: (locations) =>
        preferences.setStringList(_chosenLocationsKey, locations.toList()),
  );
  final LessonsPresenter lessonsPresenter = LessonsPresenter(
    retrieveStudentLessons: application.retrieveStudentLessons,
    assessStudentProgress: application.assessStudentProgress,
  );
  final EvaluationFormPresenter evaluationFormPresenter =
      EvaluationFormPresenter(
        suggestEvaluationDefaults: application.suggestEvaluationDefaults,
        generateEvaluationForm: application.generateEvaluationForm,
        saveFile: ({required suggestedName, required bytes}) async =>
            await FilePicker.saveFile(
              fileName: suggestedName,
              bytes: bytes,
              mimeType: 'application/pdf',
            ) !=
            null,
        today: DateTime.now,
      );

  await authPresenter.restoreSession();

  runApp(
    SamSiteApp(
      versionDisplay: versionDisplay,
      authPresenter: authPresenter,
      studentsPresenter: studentsPresenter,
      lessonsPresenter: lessonsPresenter,
      evaluationFormPresenter: evaluationFormPresenter,
      settingsPresenter: settingsPresenter,
      windowControls: windowControls,
    ),
  );
}

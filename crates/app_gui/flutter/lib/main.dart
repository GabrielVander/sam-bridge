import 'package:material_ui/material_ui.dart';
import 'package:package_info_plus/package_info_plus.dart';
import 'package:path_provider/path_provider.dart';
import 'package:sam_bridge/app/adapters/version.dart';
import 'package:sam_bridge/app/infrastructure/app.dart';
import 'package:sam_bridge/app/infrastructure/launch.dart';
import 'package:sam_bridge/app/infrastructure/rust_startup.dart';
import 'package:sam_bridge/app/infrastructure/startup_failure_app.dart';
import 'package:sam_bridge/authentication/infrastructure/auth_presenter.dart';
import 'package:sam_bridge/lessons/infrastructure/lessons_presenter.dart';
import 'package:sam_bridge/roster/infrastructure/roster_presenter.dart';
import 'package:sam_bridge/rust/app/infrastructure/application.dart';
import 'package:sam_bridge/rust/app/infrastructure/startup.dart';
import 'package:sam_bridge/rust/authentication/infrastructure/auth_bridge.dart';
import 'package:sam_bridge/rust/frb_generated.dart';
import 'package:sam_bridge/settings/adapters/settings_presenter.dart';
import 'package:sam_bridge/settings/infrastructure/app_locale.dart';
import 'package:sam_bridge/test_request/adapters/gateways/printing_document_outlet.dart';
import 'package:sam_bridge/test_request/infrastructure/test_request_presenter.dart';
import 'package:sam_bridge/window/adapters/window_controls.dart';
import 'package:sam_bridge/window/infrastructure/desktop_window.dart'
    if (dart.library.js_interop) 'package:sam_bridge/window/infrastructure/desktop_window_web.dart';
import 'package:shared_preferences/shared_preferences.dart';

const String _languageKey = 'settings.language';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();

  final PackageInfo packageInfo = await PackageInfo.fromPlatform();
  final SharedPreferencesWithCache preferences =
      await SharedPreferencesWithCache.create(
        cacheOptions: const SharedPreferencesWithCacheOptions(
          allowList: {_languageKey},
        ),
      );
  final String dataDirectory = (await getApplicationSupportDirectory()).path;
  final WindowControls? windowControls = await frameDesktopWindow();
  final SettingsPresenter settingsPresenter = _settingsPresenter(preferences);

  await launch(
    startApplication: RustStartup(
      loadBridge: _loadBridgeOnce,
      buildApplication: () =>
          buildMainApplication(dataDirectory: dataDirectory),
    ).start,
    appOver: (application) async => SamSiteApp(
      versionDisplay: formatVersion(
        version: packageInfo.version,
        buildNumber: packageInfo.buildNumber,
      ),
      authPresenter: await _restoredAuthPresenter(application),
      rosterPresenter: rosterPresenterOver(application.roster()),
      lessonsPresenter: lessonsPresenterOver(application.lessons()),
      testRequestPresenter: testRequestPresenterOver(application.testRequest()),
      documentOutlet: const PrintingDocumentOutlet(),
      settingsPresenter: settingsPresenter,
      windowControls: windowControls,
    ),
    failureOver: (report, retry) => StartupFailureApp(
      report: report,
      onRetry: retry,
      windowControls: windowControls,
      locale: appLocaleOf(settingsPresenter.stateValue),
    ),
  );
}

SettingsPresenter _settingsPresenter(SharedPreferencesWithCache preferences) =>
    SettingsPresenter(
      spokenLanguageCodes: spokenLanguageCodes,
      rememberedLanguage: preferences.getString(_languageKey),
      rememberLanguage: (languageCode) => languageCode == null
          ? preferences.remove(_languageKey)
          : preferences.setString(_languageKey, languageCode),
    );

// FRB throws when initialised twice, and starting again after a failure loads it again.
Future<void> _loadBridgeOnce() async {
  if (!RustLib.instance.initialized) await RustLib.init();
}

Future<AuthPresenter> _restoredAuthPresenter(Application application) async {
  final AuthBridge authentication = application.authentication();
  await authentication.restoreSession();

  return authPresenterOver(authentication);
}

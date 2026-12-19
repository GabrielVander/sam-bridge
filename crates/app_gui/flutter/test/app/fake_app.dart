import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:sam_bridge/app/infrastructure/app.dart';
import 'package:sam_bridge/authentication/infrastructure/auth_presenter.dart';
import 'package:sam_bridge/lessons/infrastructure/lessons_presenter.dart';
import 'package:sam_bridge/rust/lessons/adapters/lessons_state.dart';
import 'package:sam_bridge/rust/lessons/adapters/progress.dart';
import 'package:sam_bridge/roster/infrastructure/roster_presenter.dart';
import 'package:sam_bridge/rust/authentication/adapters/auth_state.dart';
import 'package:sam_bridge/settings/adapters/settings_presenter.dart';
import 'package:sam_bridge/settings/infrastructure/app_locale.dart';
import 'package:sam_bridge/test_request/infrastructure/test_request_presenter.dart';
import 'package:sam_bridge/window/adapters/window_controls.dart';

import '../authentication/fake_auth_bridge.dart';
import '../l10n/localized_app.dart';
import '../lessons/fake_lessons_bridge.dart';
import '../roster/fake_roster_bridge.dart';
import '../roster/roster_screen.dart';
import '../settings/recorded_chosen_language.dart';
import '../test_request/fake_test_request_bridge.dart';
import '../test_request/test_request_page.dart';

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
  final RosterPresenter rosterPresenter = rosterPresenterOver(
    FakeRosterBridge([
      listing([studentItem(id: '500132', name: 'Jane Doe')]),
    ]),
  );
  final LessonsPresenter lessonsPresenter = lessonsPresenterOver(
    FakeLessonsBridge(const [
      LessonsState.loaded(
        msa: [],
        method: [],
        progress: ProgressDto.noInstrumentAssigned(),
      ),
    ]),
  );

  return SamSiteApp(
    versionDisplay: versionDisplay,
    authPresenter: authPresenter,
    rosterPresenter: rosterPresenter,
    lessonsPresenter: lessonsPresenter,
    testRequestPresenter: testRequestPresenterOver(
      FakeTestRequestBridge([editing()]),
    ),
    documentOutlet: RecordingOutlet(),
    settingsPresenter: SettingsPresenter(
      spokenLanguageCodes: spokenLanguageCodes,
      chosenLanguage: RecordedChosenLanguage(
        rememberedLanguageCode: rememberedLanguage,
      ),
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

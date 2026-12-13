@TestOn('linux')
library;

import 'dart:io';

import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/authentication/infrastructure/rust_authentication.dart';
import 'package:sam_bridge/authentication/use_cases/ports/logout_use_case.dart';
import 'package:sam_bridge/authentication/use_cases/ports/restore_session_use_case.dart';
import 'package:sam_bridge/rust/api.dart';
import 'package:sam_bridge/rust/authentication/adapters/auth_state.dart';
import 'package:sam_bridge/rust/authentication/infrastructure/auth_bridge.dart';
import 'package:sam_bridge/rust/frb_generated.dart';
import 'package:sam_bridge/rust/infrastructure/startup.dart';

// `flutter test` builds the Rust library here, where FRB's own lookup does not search.
const String _rustLibrary = 'build/native_assets/linux/libapp_gui.so';

// The application built here talks to the real SAM, so never log in with it.
void main() {
  setUpAll(
    () => RustLib.init(externalLibrary: ExternalLibrary.open(_rustLibrary)),
  );
  tearDownAll(RustLib.dispose);

  test('with nothing remembered there is no session to restore', () async {
    final authentication = await _rustAuthentication();

    final outcome = await authentication.restoreSession();

    expect(outcome, const NoSessionToRestore());
  });

  test('states Rust emits reach Dart after the one it shows now', () async {
    final AuthBridge authentication = (await _application()).authentication();
    expect(authentication.state(), const AuthState.signedOut());

    final states = authentication.states().take(2).toList();
    // Without a password Rust answers by itself, so SAM is never asked.
    await authentication.logIn(email: 'user@example.com', password: '');

    expect(await states, const [
      AuthState.signedOut(),
      AuthState.missingFields(),
    ]);
  });

  test('logging out succeeds', () async {
    final authentication = await _rustAuthentication();

    final outcome = await authentication.logout();

    expect(outcome, const LoggedOut());
  });
}

Future<RustAuthentication> _rustAuthentication() async {
  final ApplicationFacade application = await _application();

  return RustAuthentication(
    login: application.login,
    restoreSession: application.restoreSession,
    logout: application.logout,
  );
}

Future<ApplicationFacade> _application() async {
  final Directory dataDirectory = await Directory.systemTemp.createTemp();
  addTearDown(() => dataDirectory.delete(recursive: true));

  return buildMainApplication(dataDirectory: dataDirectory.path);
}

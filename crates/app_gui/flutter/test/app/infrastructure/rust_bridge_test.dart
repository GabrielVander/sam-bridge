@TestOn('linux')
library;

import 'dart:io';

import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/rust/app/infrastructure/application.dart';
import 'package:sam_bridge/rust/app/infrastructure/startup.dart';
import 'package:sam_bridge/rust/authentication/adapters/auth_state.dart';
import 'package:sam_bridge/rust/authentication/infrastructure/auth_bridge.dart';
import 'package:sam_bridge/rust/frb_generated.dart';
import 'package:sam_bridge/rust/lessons/adapters/lessons_state.dart';
import 'package:sam_bridge/rust/roster/adapters/roster_state.dart';
import 'package:sam_bridge/rust/test_request/adapters/test_request_state.dart';

// `flutter test` builds the Rust library here, where FRB's own lookup does not search.
const String _rustLibrary = 'build/native_assets/linux/libapp_gui.so';

// The application built here talks to the real SAM, so never log in with it.
void main() {
  setUpAll(
    () => RustLib.init(externalLibrary: ExternalLibrary.open(_rustLibrary)),
  );
  tearDownAll(RustLib.dispose);

  test('states Rust emits reach Dart after the one it shows now', () async {
    final AuthBridge authentication = await _authentication();
    expect(authentication.state(), const AuthState.signedOut());

    final states = authentication.states().take(2).toList();
    // Without a password Rust answers by itself, so SAM is never asked.
    await authentication.logIn(email: 'user@example.com', password: '');

    expect(await states, const [
      AuthState.signedOut(),
      AuthState.missingFields(),
    ]);
  });

  test('the roster, the lessons and the test request show nothing until they are asked for', () async {
    final Application application = await _application();

    expect(await application.roster().states().first, const RosterState.idle());
    expect(
      await application.lessons().states().first,
      const LessonsState.idle(),
    );
    expect(
      await application.testRequest().states().first,
      const TestRequestState.idle(),
    );
  });

  test('with nothing remembered nobody is signed in', () async {
    final AuthBridge authentication = await _authentication();

    await authentication.restoreSession();

    expect(authentication.state(), const AuthState.signedOut());
  });

  test('signing out succeeds', () async {
    final AuthBridge authentication = await _authentication();

    await authentication.signOut();

    expect(authentication.state(), const AuthState.signedOut());
  });
}

Future<AuthBridge> _authentication() async =>
    (await _application()).authentication();

Future<Application> _application() async {
  final Directory dataDirectory = await Directory.systemTemp.createTemp();
  addTearDown(() => dataDirectory.delete(recursive: true));

  return buildMainApplication(dataDirectory: dataDirectory.path);
}

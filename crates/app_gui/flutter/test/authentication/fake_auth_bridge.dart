import 'dart:async';

import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/rust/authentication/adapters/auth_state.dart';
import 'package:sam_bridge/rust/authentication/infrastructure/auth_bridge.dart';

/// Answers each event with the state it was given for it, the way Rust would.
class FakeAuthBridge extends Fake implements AuthBridge {
  final AuthState _shown;
  final AuthState _afterLogin;
  final AuthState _afterSignOut;
  final StreamController<AuthState> _states = StreamController();
  final List<(String, String)> attempts = [];

  FakeAuthBridge({
    this._shown = const AuthState.signedOut(),
    this._afterLogin = const AuthState.signedIn(),
    this._afterSignOut = const AuthState.signedOut(),
  });

  @override
  AuthState state() => _shown;

  @override
  Stream<AuthState> states() => _states.stream;

  @override
  Future<void> logIn({required String email, required String password}) async {
    attempts.add((email, password));
    _states.add(_afterLogin);
  }

  @override
  Future<void> signOut() async => _states.add(_afterSignOut);
}

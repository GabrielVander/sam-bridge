import 'package:sam_bridge/presentation/infrastructure/rust_presenter.dart';
import 'package:sam_bridge/rust/authentication/adapters/auth_state.dart';
import 'package:sam_bridge/rust/authentication/infrastructure/auth_bridge.dart';

AuthPresenter authPresenterOver(AuthBridge rust) =>
    AuthPresenter(rust: rust, shown: rust.state(), states: rust.states());

typedef AuthPresenter = RustPresenter<AuthBridge, AuthState>;

extension SignedIn on AuthState {
  bool get isSignedIn => this is AuthState_SignedIn;
}

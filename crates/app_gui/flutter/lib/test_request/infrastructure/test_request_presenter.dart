import 'package:sam_bridge/presentation/infrastructure/rust_presenter.dart';
import 'package:sam_bridge/rust/test_request/adapters/test_request_state.dart';
import 'package:sam_bridge/rust/test_request/infrastructure/test_request_bridge.dart';

TestRequestPresenter testRequestPresenterOver(TestRequestBridge rust) =>
    TestRequestPresenter(
      rust: rust,
      shown: rust.state(),
      states: rust.states(),
    );

typedef TestRequestPresenter =
    RustPresenter<TestRequestBridge, TestRequestState>;

import 'package:sam_bridge/presentation/infrastructure/rust_presenter.dart';
import 'package:sam_bridge/rust/roster/adapters/roster_state.dart';
import 'package:sam_bridge/rust/roster/infrastructure/roster_bridge.dart';

RosterPresenter rosterPresenterOver(RosterBridge rust) =>
    RosterPresenter(rust: rust, shown: rust.state(), states: rust.states());

typedef RosterPresenter = RustPresenter<RosterBridge, RosterState>;

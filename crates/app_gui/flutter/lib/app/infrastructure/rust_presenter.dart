import 'dart:async';

import 'package:bloc_signals/bloc_signals.dart';

/// Holds the latest state of a presenter that lives in Rust, so widgets can follow it.
/// Widgets send their events straight to [rust].
class RustPresenter<Bridge, State> extends CubitSignal<State> {
  final Bridge rust;
  late final StreamSubscription<State> _following;

  RustPresenter({
    required this.rust,
    required State shown,
    required Stream<State> states,
  }) : super(initialState: shown) {
    _following = states.listen(emit);
  }

  @override
  Future<void> close() async {
    await _following.cancel();
    await super.close();
  }
}

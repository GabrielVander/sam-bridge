import 'dart:async';

import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/presentation/infrastructure/rust_presenter.dart';

void main() {
  test('shows the state Rust shows, then each one Rust emits', () async {
    final states = StreamController<String>();
    final presenter = RustPresenter(
      rust: 'the bridge',
      shown: 'first',
      states: states.stream,
    );
    expect(presenter.stateValue, 'first');

    states.add('second');
    await pumpEventQueue();

    expect(presenter.stateValue, 'second');
  });

  test('stops following Rust once closed', () async {
    final states = StreamController<String>();
    final presenter = RustPresenter(
      rust: 'the bridge',
      shown: 'first',
      states: states.stream,
    );

    await presenter.close();

    expect(states.hasListener, isFalse);
  });
}

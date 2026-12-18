import 'dart:async';

import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/rust/test_request/adapters/test_request_state.dart';
import 'package:sam_bridge/rust/test_request/infrastructure/test_request_bridge.dart';

/// Answers each draft with the next of the given states, the way Rust would,
/// and records every draft and revision it is sent.
class FakeTestRequestBridge extends Fake implements TestRequestBridge {
  final List<TestRequestState> _answers;
  final StreamController<TestRequestState> _states = StreamController();
  final List<String> drafted = [];
  final List<TestRequestDto> revised = [];

  FakeTestRequestBridge(List<TestRequestState> answers)
    : _answers = [...answers];

  @override
  TestRequestState state() => const TestRequestState.idle();

  @override
  Stream<TestRequestState> states() => _states.stream;

  @override
  Future<void> draft({required String studentId}) async {
    drafted.add(studentId);
    if (_answers.isNotEmpty) _states.add(_answers.removeAt(0));
  }

  @override
  Future<void> revise({required TestRequestDto request}) async {
    revised.add(request);
  }
}

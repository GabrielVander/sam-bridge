import 'dart:async';

import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/rust/lessons/adapters/lessons_state.dart';
import 'package:sam_bridge/rust/lessons/infrastructure/lessons_bridge.dart';

/// Answers each load with the next of the given states, the way Rust would.
class FakeLessonsBridge extends Fake implements LessonsBridge {
  final List<LessonsState> _answers;
  final StreamController<LessonsState> _states = StreamController();
  final List<String> loaded = [];

  FakeLessonsBridge(List<LessonsState> answers) : _answers = [...answers];

  @override
  LessonsState state() => const LessonsState.idle();

  @override
  Stream<LessonsState> states() => _states.stream;

  @override
  Future<void> load({required String studentId}) async {
    loaded.add(studentId);
    _states.add(_answers.removeAt(0));
  }
}

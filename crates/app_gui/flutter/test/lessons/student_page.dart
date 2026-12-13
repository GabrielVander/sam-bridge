import 'package:bloc_signals_flutter/bloc_signals_flutter.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:sam_bridge/lessons/infrastructure/lessons_presenter.dart';
import 'package:sam_bridge/lessons/infrastructure/student_screen.dart';
import 'package:sam_bridge/rust/lessons/adapters/lessons_state.dart';
import 'package:sam_bridge/rust/lessons/adapters/progress.dart';

import '../l10n/localized_app.dart';
import 'fake_lessons_bridge.dart';

/// Rust answers each load of the student with the next of [states].
///
/// Returns the id of every student Rust was asked to load.
Future<List<String>> pumpStudent(
  WidgetTester tester, {
  String? studentName,
  List<LessonsState>? states,
  Locale locale = portuguese,
}) async {
  final lessons = FakeLessonsBridge(states ?? [loaded()]);

  await tester.pumpWidget(
    BlocSignalProvider<LessonsPresenter>.value(
      value: lessonsPresenterOver(lessons),
      child: localizedApp(
        locale: locale,
        home: StudentScreen(studentId: '500132', studentName: studentName),
      ),
    ),
  );
  await tester.pumpAndSettle();
  return lessons.loaded;
}

LessonsState loaded({
  List<LessonItemDto> msa = const [],
  List<LessonItemDto> method = const [],
  ProgressDto progress = const ProgressDto.noInstrumentAssigned(),
}) => LessonsState.loaded(msa: msa, method: method, progress: progress);

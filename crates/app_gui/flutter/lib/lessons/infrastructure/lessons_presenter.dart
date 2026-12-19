import 'package:sam_bridge/presentation/infrastructure/rust_presenter.dart';
import 'package:sam_bridge/rust/lessons/adapters/lessons_state.dart';
import 'package:sam_bridge/rust/lessons/infrastructure/lessons_bridge.dart';

LessonsPresenter lessonsPresenterOver(LessonsBridge rust) =>
    LessonsPresenter(rust: rust, shown: rust.state(), states: rust.states());

typedef LessonsPresenter = RustPresenter<LessonsBridge, LessonsState>;

import 'package:sam_bridge/lessons/adapters/lessons_view_models.dart';
import 'package:sam_bridge/lessons/use_cases/ports/retrieve_student_lessons_use_case.dart';

class LessonsMapper {
  static StudentLessonsView toViewModel(StudentLessons lessons) =>
      StudentLessonsView(
        msa: lessons.msa
            .map((lesson) => _toItem(lesson, LessonKind.msa))
            .toList(),
        method: lessons.method
            .map((lesson) => _toItem(lesson, LessonKind.method))
            .toList(),
      );

  static LessonItem _toItem(Lesson lesson, LessonKind kind) => LessonItem(
    kind: kind,
    id: lesson.id ?? '',
    date: lesson.date,
    phase: _formatRange(lesson.phase),
    page: _formatRange(lesson.page),
    lesson: _formatRange(lesson.lesson),
    clef: lesson.clef,
    description: lesson.description ?? '',
    instructor: lesson.instructor ?? '',
    method: lesson.method ?? '',
  );

  static String _formatRange(Range? range) {
    if (range == null) return '';
    if (range.from == range.to) return range.from;
    return '${range.from} - ${range.to}';
  }
}

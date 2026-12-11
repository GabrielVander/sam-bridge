import 'package:sam_bridge/lessons/use_cases/ports/clef.dart';

class StudentLessonsView {
  final List<LessonItem> msa;
  final List<LessonItem> method;

  const StudentLessonsView({required this.msa, required this.method});
}

class LessonItem {
  final LessonKind kind;
  final String id;
  final DateTime? date;
  final String phase;
  final String page;
  final String lesson;
  final Clef? clef;
  final String description;
  final String instructor;
  final String method;

  const LessonItem({
    required this.kind,
    required this.id,
    this.date,
    required this.phase,
    required this.page,
    required this.lesson,
    this.clef,
    required this.description,
    required this.instructor,
    required this.method,
  });

  bool get hasNotes =>
      clef != null || description.isNotEmpty || instructor.isNotEmpty;
}

enum LessonKind { msa, method }

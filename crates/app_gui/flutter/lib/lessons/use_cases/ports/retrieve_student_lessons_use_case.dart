import 'package:equatable/equatable.dart';
import 'package:sam_bridge/rust/errors/adapters/error_report.dart';
import 'package:sam_bridge/lessons/use_cases/ports/clef.dart';

typedef RetrieveStudentLessonsUseCase =
    Future<RetrieveStudentLessonsOutcome> Function({required String studentId});

sealed class RetrieveStudentLessonsOutcome {
  const RetrieveStudentLessonsOutcome();
}

final class LessonsRetrieved extends RetrieveStudentLessonsOutcome
    with Equatable {
  final StudentLessons lessons;

  const LessonsRetrieved(this.lessons);

  @override
  List<Object?> get props => [lessons];
}

final class RetrieveStudentLessonsFailed extends RetrieveStudentLessonsOutcome
    with Equatable {
  final ErrorReportDto report;

  const RetrieveStudentLessonsFailed(this.report);

  @override
  List<Object?> get props => [report];
}

class StudentLessons extends Equatable {
  final List<Lesson> msa;
  final List<Lesson> method;

  const StudentLessons({this.msa = const [], this.method = const []});

  @override
  List<Object?> get props => [msa, method];
}

class Lesson extends Equatable {
  final String? id;
  final DateTime? date;
  final Range? phase;
  final Range? page;
  final Range? lesson;
  final Clef? clef;
  final String? description;
  final String? instructor;
  final String? method;

  const Lesson({
    this.id,
    this.date,
    this.phase,
    this.page,
    this.lesson,
    this.clef,
    this.description,
    this.instructor,
    this.method,
  });

  @override
  List<Object?> get props => [
    id,
    date,
    phase,
    page,
    lesson,
    clef,
    description,
    instructor,
    method,
  ];
}

class Range extends Equatable {
  final String from;
  final String to;

  const Range(this.from, this.to);

  @override
  List<Object?> get props => [from, to];
}

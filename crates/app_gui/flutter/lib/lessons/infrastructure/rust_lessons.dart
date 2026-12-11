import 'package:sam_bridge/errors/infrastructure/error_report_mapper.dart';
import 'package:sam_bridge/errors/infrastructure/rust_call.dart';
import 'package:sam_bridge/lessons/use_cases/ports/clef.dart';
import 'package:sam_bridge/lessons/use_cases/ports/retrieve_student_lessons_use_case.dart';
import 'package:sam_bridge/rust/api/lessons.dart';

class RustLessons {
  final Future<RetrieveStudentLessonsOutcomeDto> Function({
    required String studentId,
  })
  _retrieveStudentLessons;

  RustLessons({required this._retrieveStudentLessons});

  Future<RetrieveStudentLessonsOutcome> retrieveStudentLessons({
    required String studentId,
  }) => callRust(
    () async =>
        _lessonsOutcome(await _retrieveStudentLessons(studentId: studentId)),
    whenThrown: RetrieveStudentLessonsFailed.new,
  );

  static RetrieveStudentLessonsOutcome _lessonsOutcome(
    RetrieveStudentLessonsOutcomeDto dto,
  ) => switch (dto) {
    RetrieveStudentLessonsOutcomeDto_Success(:final lessons) =>
      LessonsRetrieved(
        StudentLessons(
          msa: lessons.msa.map(_lesson).toList(),
          method: lessons.method.map(_lesson).toList(),
        ),
      ),
    RetrieveStudentLessonsOutcomeDto_Failure(:final report) =>
      RetrieveStudentLessonsFailed(ErrorReportMapper.fromDto(report)),
  };

  static Lesson _lesson(LessonDto dto) => Lesson(
    id: dto.id,
    date: _date(dto.date),
    phase: _range(dto.phase),
    page: _range(dto.page),
    lesson: _range(dto.lesson),
    clef: _clef(dto.clef),
    description: dto.description,
    instructor: dto.instructor,
    method: dto.method,
  );

  static DateTime? _date(DateDto? date) =>
      date == null ? null : DateTime(date.year, date.month, date.day);

  static Range? _range(RangeDto? range) =>
      range == null ? null : Range(range.from, range.to);

  static Clef? _clef(ClefDto? clef) => switch (clef) {
    ClefDto.g => Clef.g,
    ClefDto.c => Clef.c,
    ClefDto.f => Clef.f,
    null => null,
  };
}

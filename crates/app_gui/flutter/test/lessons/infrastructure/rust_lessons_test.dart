import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_reason.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';
import 'package:sam_bridge/lessons/infrastructure/rust_lessons.dart';
import 'package:sam_bridge/lessons/use_cases/ports/clef.dart';
import 'package:sam_bridge/lessons/use_cases/ports/retrieve_student_lessons_use_case.dart';
import 'package:sam_bridge/rust/errors/adapters/error_report.dart';
import 'package:sam_bridge/rust/api/lessons.dart';

void main() {
  group('RustLessons.retrieveStudentLessons', () {
    test('asks Rust for the lessons of the given student', () async {
      final List<String> asked = [];
      final lessons = RustLessons(
        retrieveStudentLessons: ({required studentId}) async {
          asked.add(studentId);
          return lessonsAnswer();
        },
      );

      await lessons.retrieveStudentLessons(studentId: '500132');

      expect(asked, ['500132']);
    });

    test(
      'a recorded lesson keeps everything SAM wrote, in its category',
      () async {
        final outcome = await lessonsAnswering(
          lessonsAnswer(
            msa: [
              const LessonDto(
                id: '7',
                date: DateDto(year: 2024, month: 2, day: 1),
                phase: RangeDto(from: '2', to: '3'),
                page: RangeDto(from: '10', to: '10'),
                lesson: RangeDto(from: '4', to: '4'),
                clef: ClefDto.f,
                description: 'Escalas maiores',
                instructor: 'Maria Souza',
                method: 'Bona',
              ),
            ],
            method: [const LessonDto(id: '8')],
          ),
        );

        expect(
          outcome,
          LessonsRetrieved(
            StudentLessons(
              msa: [
                Lesson(
                  id: '7',
                  date: DateTime(2024, 2, 1),
                  phase: const Range('2', '3'),
                  page: const Range('10', '10'),
                  lesson: const Range('4', '4'),
                  clef: Clef.f,
                  description: 'Escalas maiores',
                  instructor: 'Maria Souza',
                  method: 'Bona',
                ),
              ],
              method: const [Lesson(id: '8')],
            ),
          ),
        );
      },
    );

    test('every clef is recognised', () async {
      for (final (dto, clef) in [
        (ClefDto.g, Clef.g),
        (ClefDto.c, Clef.c),
        (ClefDto.f, Clef.f),
      ]) {
        final outcome = await lessonsAnswering(
          lessonsAnswer(msa: [LessonDto(clef: dto)]),
        );

        expect(
          (outcome as LessonsRetrieved).lessons.msa.single.clef,
          clef,
          reason: '$dto',
        );
      }
    });

    test('a failure carries its reason and details', () async {
      final outcome = await lessonsAnswering(
        const RetrieveStudentLessonsOutcomeDto.failure(
          report: ErrorReportDto(
            kind: ErrorKindDto.network,
            details: 'connection refused',
          ),
        ),
      );

      expect(
        outcome,
        const RetrieveStudentLessonsFailed(
          ErrorReport(
            reason: ErrorReason.network,
            details: 'connection refused',
          ),
        ),
      );
    });

    test('a thrown error is a generic failure naming the error', () async {
      final outcome = await RustLessons(
        retrieveStudentLessons: ({required studentId}) async =>
            throw StateError('bridge down'),
      ).retrieveStudentLessons(studentId: '500132');

      final report = (outcome as RetrieveStudentLessonsFailed).report;
      expect(report.reason, ErrorReason.generic);
      expect(report.details, contains('bridge down'));
    });
  });
}

Future<RetrieveStudentLessonsOutcome> lessonsAnswering(
  RetrieveStudentLessonsOutcomeDto dto,
) =>
    RustLessons(retrieveStudentLessons: ({required studentId}) async => dto)
        .retrieveStudentLessons(studentId: '500132');

RetrieveStudentLessonsOutcomeDto lessonsAnswer({
  List<LessonDto> msa = const [],
  List<LessonDto> method = const [],
}) => RetrieveStudentLessonsOutcomeDto.success(
  lessons: StudentLessonsDto(msa: msa, method: method),
);

import 'package:sam_bridge/rust/api/lessons.dart';

typedef RetrieveStudentLessonsUseCase =
    Future<RetrieveStudentLessonsOutcomeDto> Function({
      required String studentId,
    });

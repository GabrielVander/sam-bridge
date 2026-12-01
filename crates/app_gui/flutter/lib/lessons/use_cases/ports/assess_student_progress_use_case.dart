import 'package:sam_bridge/rust/api/progress.dart';

typedef AssessStudentProgressUseCase =
    Future<AssessStudentProgressOutcomeDto> Function({
      required String studentId,
    });

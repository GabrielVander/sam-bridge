import 'package:sam_bridge/rust/api/evaluation_form.dart';
import 'package:sam_bridge/rust/api/lessons.dart';

typedef GenerateEvaluationFormUseCase =
    Future<GenerateEvaluationFormOutcomeDto> Function({
      required String studentId,
      required DateDto testDate,
      required EvaluationDto evaluation,
    });

import 'package:flutter_application/rust/api/evaluation_form.dart';
import 'package:flutter_application/rust/api/lessons.dart';

typedef GenerateEvaluationFormUseCase =
    Future<GenerateEvaluationFormOutcomeDto> Function({
      required String studentId,
      required DateDto testDate,
      required EvaluationDto evaluation,
    });

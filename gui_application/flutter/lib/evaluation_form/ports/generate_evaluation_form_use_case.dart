import 'package:flutter_application/rust/api/evaluation_form.dart';

typedef GenerateEvaluationFormUseCase =
    Future<GenerateEvaluationFormOutcomeDto> Function({
      required String studentId,
    });

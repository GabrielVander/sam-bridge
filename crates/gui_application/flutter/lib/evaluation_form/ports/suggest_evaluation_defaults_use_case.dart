import 'package:flutter_application/rust/api/evaluation_form.dart';

typedef SuggestEvaluationDefaultsUseCase =
    Future<SuggestEvaluationDefaultsOutcomeDto> Function({
      required String studentId,
    });

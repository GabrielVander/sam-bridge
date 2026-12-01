import 'package:sam_bridge/rust/api/evaluation_form.dart';

typedef SuggestEvaluationDefaultsUseCase =
    Future<SuggestEvaluationDefaultsOutcomeDto> Function({
      required String studentId,
    });

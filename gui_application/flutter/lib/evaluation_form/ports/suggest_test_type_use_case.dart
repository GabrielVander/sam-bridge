import 'package:flutter_application/rust/api/evaluation_form.dart';

typedef SuggestTestTypeUseCase = Future<SuggestTestTypeOutcomeDto> Function({
  required String studentId,
});

import 'package:sam_bridge/evaluation_form/adapters/evaluation_form_choices.dart';
import 'package:sam_bridge/rust/api/evaluation_form.dart';
import 'package:sam_bridge/rust/api/lessons.dart';

abstract final class EvaluationFormMapper {
  static EvaluationOption optionOf(TestTypeDto testType) => switch (testType) {
    TestTypeDto.youthService => EvaluationOption.youthService,
    TestTypeDto.officialService => EvaluationOption.officialService,
    TestTypeDto.officialization => EvaluationOption.officialization,
    TestTypeDto.exchange => EvaluationOption.exchange,
    TestTypeDto.return_ => EvaluationOption.returning,
  };

  static DateDto dateOf(DateTime date) =>
      DateDto(year: date.year, month: date.month, day: date.day);

  static EvaluationDto evaluationOf(EvaluationFormChoices choices) =>
      switch (choices.option) {
        EvaluationOption.youthService => _test(
          TestTypeDto.youthService,
          choices,
        ),
        EvaluationOption.officialService => _test(
          TestTypeDto.officialService,
          choices,
        ),
        EvaluationOption.officialization => _test(
          TestTypeDto.officialization,
          choices,
        ),
        EvaluationOption.exchange => _test(TestTypeDto.exchange, choices),
        EvaluationOption.returning => _test(TestTypeDto.return_, choices),
        EvaluationOption.msaConclusion => const EvaluationDto.msaConclusion(),
      };

  static EvaluationDto _test(
    TestTypeDto testType,
    EvaluationFormChoices choices,
  ) => EvaluationDto.test(
    testType: testType,
    practicalOnly: choices.practicalOnly,
    methodName: choices.methodName,
  );
}

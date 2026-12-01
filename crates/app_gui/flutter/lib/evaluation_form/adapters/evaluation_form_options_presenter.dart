import 'package:bloc_signals/bloc_signals.dart';
import 'package:sam_bridge/evaluation_form/adapters/evaluation_form_choices.dart';

class EvaluationFormOptionsPresenter
    extends CubitSignal<EvaluationFormOptionsView> {
  EvaluationFormOptionsPresenter({
    required DateTime testDate,
    required EvaluationOption? option,
    required String methodName,
  }) : super(
         initialState: EvaluationFormOptionsView(
           testDate: testDate,
           option: option,
           practicalOnly: false,
           methodName: methodName,
         ),
       );

  void choosePracticalOnly(bool? practicalOnly) {
    emit(stateValue._with(practicalOnly: practicalOnly ?? false));
  }

  void chooseMethodName(String methodName) {
    emit(stateValue._with(methodName: methodName));
  }

  void chooseDate(DateTime? picked) {
    if (picked == null) return;
    emit(stateValue._with(testDate: picked));
  }

  void chooseOption(EvaluationOption? option) {
    emit(
      EvaluationFormOptionsView(
        testDate: stateValue.testDate,
        option: option,
        practicalOnly:
            stateValue.practicalOnly &&
            option != EvaluationOption.msaConclusion,
        methodName: stateValue.methodName,
      ),
    );
  }
}

final class EvaluationFormOptionsView {
  final DateTime testDate;
  final EvaluationOption? option;
  final bool practicalOnly;
  final String methodName;

  const EvaluationFormOptionsView({
    required this.testDate,
    required this.option,
    required this.practicalOnly,
    required this.methodName,
  });

  bool get practicalOnlyAvailable => option != EvaluationOption.msaConclusion;

  bool get methodAvailable => option != EvaluationOption.msaConclusion;

  EvaluationFormChoices? get choices => switch (option) {
    final EvaluationOption option => EvaluationFormChoices(
      testDate: testDate,
      option: option,
      practicalOnly: practicalOnly,
      methodName: methodName,
    ),
    null => null,
  };

  EvaluationFormOptionsView _with({
    DateTime? testDate,
    bool? practicalOnly,
    String? methodName,
  }) => EvaluationFormOptionsView(
    testDate: testDate ?? this.testDate,
    option: option,
    practicalOnly: practicalOnly ?? this.practicalOnly,
    methodName: methodName ?? this.methodName,
  );
}

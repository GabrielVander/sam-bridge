final class EvaluationFormChoices {
  final DateTime testDate;
  final EvaluationOption option;
  final bool practicalOnly;
  final String methodName;

  const EvaluationFormChoices({
    required this.testDate,
    required this.option,
    required this.practicalOnly,
    required this.methodName,
  });
}

enum EvaluationOption {
  youthService,
  officialService,
  officialization,
  exchange,
  returning,
  msaConclusion,
}

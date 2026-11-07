final class EvaluationFormChoices {
  final DateTime testDate;
  final EvaluationOption option;
  final bool practicalOnly;

  const EvaluationFormChoices({
    required this.testDate,
    required this.option,
    required this.practicalOnly,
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

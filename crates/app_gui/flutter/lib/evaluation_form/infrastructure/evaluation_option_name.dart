import 'package:sam_bridge/evaluation_form/adapters/evaluation_form_choices.dart';
import 'package:sam_bridge/l10n/app_localizations.dart';

extension EvaluationOptionName on AppLocalizations {
  String evaluationOptionName(EvaluationOption option) => switch (option) {
    EvaluationOption.youthService => evaluationOptionYouthService,
    EvaluationOption.officialService => evaluationOptionOfficialService,
    EvaluationOption.officialization => evaluationOptionOfficialization,
    EvaluationOption.exchange => evaluationOptionExchange,
    EvaluationOption.returning => evaluationOptionReturning,
    EvaluationOption.msaConclusion => evaluationOptionMsaConclusion,
  };
}

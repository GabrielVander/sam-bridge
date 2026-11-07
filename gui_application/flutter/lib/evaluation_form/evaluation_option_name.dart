import 'package:flutter_application/evaluation_form/evaluation_form_choices.dart';
import 'package:flutter_application/l10n/app_localizations.dart';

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

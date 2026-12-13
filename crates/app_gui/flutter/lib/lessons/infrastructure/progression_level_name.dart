import 'package:sam_bridge/l10n/app_localizations.dart';
import 'package:sam_bridge/rust/lessons/adapters/progress.dart';

extension ProgressionLevelName on AppLocalizations {
  String progressionLevelName(ProgressionLevelDto level) => switch (level) {
    ProgressionLevelDto.candidate => levelCandidate,
    ProgressionLevelDto.practice => levelPractice,
    ProgressionLevelDto.youthService => levelYouthService,
    ProgressionLevelDto.officialService => levelOfficialService,
    ProgressionLevelDto.officialized => levelOfficialized,
  };
}

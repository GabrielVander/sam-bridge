import 'package:sam_bridge/l10n/app_localizations.dart';
import 'package:sam_bridge/rust/roster/adapters/student.dart';

extension PositionName on AppLocalizations {
  String positionName(StudentPositionDto position) => switch (position) {
    StudentPositionDto_Candidate() => levelCandidate,
    StudentPositionDto_Practice() => levelPractice,
    StudentPositionDto_YouthService() => levelYouthService,
    StudentPositionDto_OfficialService() => levelOfficialService,
    StudentPositionDto_Officialized() => levelOfficialized,
    StudentPositionDto_YouthServiceHalfHour() =>
      '$levelYouthService / $levelHalfHour',
    StudentPositionDto_YouthServicePractice() =>
      '$levelYouthService / $levelPractice',
    StudentPositionDto_GemSecretary() => positionGemSecretary,
    StudentPositionDto_Invalid(:final raw) => raw,
  };
}

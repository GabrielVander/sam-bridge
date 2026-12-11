import 'package:sam_bridge/l10n/app_localizations.dart';
import 'package:sam_bridge/musician_level/infrastructure/level_name.dart';
import 'package:sam_bridge/roster/use_cases/ports/student_position.dart';

extension PositionName on AppLocalizations {
  String positionName(StudentPosition position) => switch (position) {
    LeveledPosition(:final levels) => levels.map(levelName).join(' / '),
    GemSecretaryPosition() => positionGemSecretary,
    UnrecognizedPosition(:final raw) => raw,
  };
}

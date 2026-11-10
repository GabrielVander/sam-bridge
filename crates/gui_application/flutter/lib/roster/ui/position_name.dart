import 'package:sam_bridge/l10n/app_localizations.dart';
import 'package:sam_bridge/roster/adapters/student_position.dart';
import 'package:sam_bridge/shared/level_name.dart';

extension PositionName on AppLocalizations {
  String positionName(StudentPosition position) => switch (position) {
    LeveledPosition(:final levels) => levels.map(levelName).join(' / '),
    GemSecretaryPosition() => positionGemSecretary,
    UnrecognizedPosition(:final raw) => raw,
  };
}

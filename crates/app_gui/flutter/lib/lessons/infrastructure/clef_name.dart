import 'package:sam_bridge/l10n/app_localizations.dart';
import 'package:sam_bridge/lessons/adapters/lessons_view_models.dart';
import 'package:sam_bridge/lessons/use_cases/ports/clef.dart';

extension ClefName on AppLocalizations {
  String clefName(Clef clef) => switch (clef) {
    Clef.g => clefG,
    Clef.c => clefC,
    Clef.f => clefF,
  };
}

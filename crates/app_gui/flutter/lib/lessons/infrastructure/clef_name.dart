import 'package:sam_bridge/l10n/app_localizations.dart';
import 'package:sam_bridge/rust/lessons/adapters/lessons_state.dart';

extension ClefName on AppLocalizations {
  String clefName(ClefDto clef) => switch (clef) {
    ClefDto.g => clefG,
    ClefDto.c => clefC,
    ClefDto.f => clefF,
  };
}

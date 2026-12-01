import 'dart:ui';

import 'package:sam_bridge/l10n/app_localizations.dart';
import 'package:sam_bridge/settings/adapters/settings_presenter.dart';

final List<String> spokenLanguageCodes = List.unmodifiable([
  for (final Locale locale in AppLocalizations.supportedLocales)
    locale.languageCode,
]);

Locale? appLocaleOf(SettingsState settings) =>
    switch (settings.appLanguageCode) {
      final String languageCode => Locale(languageCode),
      null => null,
    };

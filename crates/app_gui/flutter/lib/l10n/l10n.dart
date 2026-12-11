import 'package:flutter/widgets.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:intl/intl.dart';
import 'package:sam_bridge/l10n/app_localizations.dart';

const List<LocalizationsDelegate<dynamic>> localizationsDelegates = [
  AppLocalizations.delegate,
  GlobalMaterialLocalizations.delegate,
  GlobalCupertinoLocalizations.delegate,
  GlobalWidgetsLocalizations.delegate,
];

extension L10n on BuildContext {
  AppLocalizations get l10n => AppLocalizations.of(this);

  String shortDate(DateTime date) =>
      DateFormat.yMd(Localizations.localeOf(this).toString()).format(date);
}

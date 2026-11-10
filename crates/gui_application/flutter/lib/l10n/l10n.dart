import 'package:flutter/widgets.dart';
import 'package:intl/intl.dart';
import 'package:sam_bridge/l10n/app_localizations.dart';

extension L10n on BuildContext {
  AppLocalizations get l10n => AppLocalizations.of(this);

  String shortDate(DateTime date) =>
      DateFormat.yMd(Localizations.localeOf(this).toString()).format(date);
}

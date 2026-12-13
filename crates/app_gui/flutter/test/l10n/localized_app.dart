import 'package:material_ui/material_ui.dart';
import 'package:sam_bridge/l10n/app_localizations.dart';
import 'package:sam_bridge/l10n/l10n.dart';
import 'package:flutter_test/flutter_test.dart';

const Locale portuguese = Locale('pt');

const Locale brazilianPortuguese = Locale('pt', 'BR');

void setOsLocale(WidgetTester tester, Locale locale) {
  tester.platformDispatcher.localesTestValue = [locale];
  addTearDown(tester.platformDispatcher.clearLocalesTestValue);
}

Future<void> pumpInApp(
  WidgetTester tester,
  Widget child, {
  Locale locale = portuguese,
}) => tester.pumpWidget(
  localizedApp(
    locale: locale,
    home: Scaffold(body: child),
  ),
);

MaterialApp localizedApp({required Widget home, Locale locale = portuguese}) =>
    MaterialApp(
      localizationsDelegates: localizationsDelegates,
      supportedLocales: AppLocalizations.supportedLocales,
      locale: locale,
      home: home,
    );

MaterialApp localizedRouterApp(
  RouterConfig<Object> router, {
  Locale locale = portuguese,
}) => MaterialApp.router(
  localizationsDelegates: localizationsDelegates,
  supportedLocales: AppLocalizations.supportedLocales,
  locale: locale,
  routerConfig: router,
);

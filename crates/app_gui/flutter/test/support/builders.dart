import 'package:material_ui/material_ui.dart';
import 'package:flutter_test/flutter_test.dart';

import 'localization.dart';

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

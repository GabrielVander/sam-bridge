import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/localization.dart';

void main() {
  testWidgets('Material speaks Portuguese in a Portuguese app', (
    tester,
  ) async {
    final material = await materialLocalizationsIn(tester, portuguese);

    expect(material.backButtonTooltip, 'Voltar');
  });

  testWidgets('Material speaks English in an English app', (tester) async {
    final material = await materialLocalizationsIn(tester, const Locale('en'));

    expect(material.backButtonTooltip, 'Back');
  });
}

Future<MaterialLocalizations> materialLocalizationsIn(
  WidgetTester tester,
  Locale locale,
) async {
  late MaterialLocalizations material;
  await tester.pumpWidget(
    localizedApp(
      locale: locale,
      home: Builder(
        builder: (context) {
          material = MaterialLocalizations.of(context);
          return const SizedBox();
        },
      ),
    ),
  );

  return material;
}

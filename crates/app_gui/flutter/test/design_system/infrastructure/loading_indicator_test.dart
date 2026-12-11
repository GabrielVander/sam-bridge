import 'package:material_ui/material_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/design_system/infrastructure/loading_indicator.dart';

import '../../support/localization.dart';

const _slowNotice = 'O SAM está demorando para responder';

void main() {
  group('LoadingIndicator', () {
    testWidgets('shows a spinner and no message at first', (tester) async {
      await pumpIndicator(tester);

      expect(find.byType(CircularProgressIndicator), findsOneWidget);
      expect(find.textContaining(_slowNotice), findsNothing);
    });

    testWidgets('stays quiet for the first ten seconds', (tester) async {
      await pumpIndicator(tester);

      await tester.pump(const Duration(seconds: 9, milliseconds: 999));

      expect(find.textContaining(_slowNotice), findsNothing);
    });

    testWidgets('explains the wait after ten seconds, keeping the spinner', (
      tester,
    ) async {
      await pumpIndicator(tester);

      await tester.pump(const Duration(seconds: 10));

      expect(find.textContaining(_slowNotice), findsOneWidget);
      expect(find.byType(CircularProgressIndicator), findsOneWidget);
    });

    testWidgets('leaves no timer behind when removed before it fires', (
      tester,
    ) async {
      await pumpIndicator(tester);

      await tester.pumpWidget(const SizedBox.shrink());

      // A timer still pending here would fail the test when it ends.
    });
  });
}

Future<void> pumpIndicator(WidgetTester tester) => tester.pumpWidget(
  localizedApp(home: const Scaffold(body: LoadingIndicator())),
);

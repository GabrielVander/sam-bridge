import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:sam_bridge/app/infrastructure/launch.dart';
import 'package:sam_bridge/app/use_cases/ports/start_application.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_reason.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';

import '../../l10n/localized_app.dart';

void main() {
  testWidgets('a started application shows the app', (tester) async {
    await launch(
      startApplication: () async => const ApplicationStarted('the application'),
      appOver: _appNaming,
      failureOver: _failureNaming,
    );
    await tester.pumpAndSettle();

    expect(find.text('the application'), findsOneWidget);
  });

  testWidgets('a failed start shows why', (tester) async {
    await launch<String>(
      startApplication: () async => const StartupFailed(
        ErrorReport(reason: ErrorReason.generic, details: 'out of bounds'),
      ),
      appOver: _appNaming,
      failureOver: _failureNaming,
    );
    await tester.pumpAndSettle();

    expect(find.text('out of bounds'), findsOneWidget);
  });

  testWidgets('trying again after a failure shows the app once it starts', (
    tester,
  ) async {
    final List<StartupOutcome<String>> outcomes = [
      const StartupFailed(
        ErrorReport(reason: ErrorReason.generic, details: 'out of bounds'),
      ),
      const ApplicationStarted('the application'),
    ];
    await launch(
      startApplication: () async => outcomes.removeAt(0),
      appOver: _appNaming,
      failureOver: _failureNaming,
    );
    await tester.pumpAndSettle();

    await tester.tap(find.text('out of bounds'));
    await tester.pumpAndSettle();

    expect(find.text('the application'), findsOneWidget);
  });
}

Future<Widget> _appNaming(String application) async =>
    localizedApp(home: Text(application));

Widget _failureNaming(ErrorReport report, VoidCallback retry) => localizedApp(
  home: TextButton(onPressed: retry, child: Text(report.details)),
);

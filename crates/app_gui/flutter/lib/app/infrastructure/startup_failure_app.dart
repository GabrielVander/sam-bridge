import 'package:flutter/material.dart';
import 'package:sam_bridge/app/infrastructure/app.dart';
import 'package:sam_bridge/design_system/infrastructure/error_panel.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';
import 'package:sam_bridge/l10n/app_localizations.dart';
import 'package:sam_bridge/l10n/l10n.dart';
import 'package:sam_bridge/window/adapters/window_controls.dart';
import 'package:sam_bridge/window/infrastructure/window_title_bar.dart';

class StartupFailureApp extends StatelessWidget {
  final ErrorReport report;
  final VoidCallback onRetry;
  final WindowControls? windowControls;
  final Locale? locale;

  const StartupFailureApp({
    super.key,
    required this.report,
    required this.onRetry,
    this.windowControls,
    this.locale,
  });

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      onGenerateTitle: (context) => context.l10n.appTitle,
      localizationsDelegates: AppLocalizations.localizationsDelegates,
      supportedLocales: AppLocalizations.supportedLocales,
      locale: locale,
      debugShowCheckedModeBanner: false,
      theme: buildTheme(),
      home: Scaffold(
        appBar: windowControls == null
            ? null
            : WindowTitleBar(title: '', controls: windowControls),
        body: ErrorPanel(report: report, onRetry: onRetry),
      ),
    );
  }
}

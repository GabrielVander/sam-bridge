import 'package:bloc_signals_flutter/bloc_signals_flutter.dart';
import 'package:material_ui/material_ui.dart';
import 'package:go_router/go_router.dart';
import 'package:sam_bridge/app/infrastructure/router.dart';
import 'package:sam_bridge/authentication/infrastructure/auth_presenter.dart';
import 'package:sam_bridge/l10n/app_localizations.dart';
import 'package:sam_bridge/l10n/l10n.dart';
import 'package:sam_bridge/lessons/infrastructure/lessons_presenter.dart';
import 'package:sam_bridge/roster/infrastructure/roster_presenter.dart';
import 'package:sam_bridge/rust/authentication/adapters/auth_state.dart';
import 'package:sam_bridge/settings/adapters/settings_presenter.dart';
import 'package:sam_bridge/settings/infrastructure/app_locale.dart';
import 'package:sam_bridge/test_request/infrastructure/test_request_presenter.dart';
import 'package:sam_bridge/test_request/adapters/gateways/document_outlet.dart';
import 'package:sam_bridge/window/adapters/window_controls.dart';

class SamSiteApp extends StatefulWidget {
  final String versionDisplay;
  final AuthPresenter authPresenter;
  final RosterPresenter rosterPresenter;
  final LessonsPresenter lessonsPresenter;
  final TestRequestPresenter testRequestPresenter;
  final DocumentOutletGateway documentOutlet;
  final SettingsPresenter settingsPresenter;
  final WindowControls? windowControls;

  const SamSiteApp({
    super.key,
    required this.versionDisplay,
    required this.authPresenter,
    required this.rosterPresenter,
    required this.lessonsPresenter,
    required this.testRequestPresenter,
    required this.documentOutlet,
    required this.settingsPresenter,
    this.windowControls,
  });

  @override
  State<SamSiteApp> createState() => _SamSiteAppState();
}

class _SamSiteAppState extends State<SamSiteApp> {
  late final GoRouter _router = buildRouter(
    appVersion: widget.versionDisplay,
    windowControls: widget.windowControls,
    authPresenter: widget.authPresenter,
    documentOutlet: widget.documentOutlet,
  );

  @override
  Widget build(BuildContext context) {
    return MultiBlocSignalProvider(
      providers: [
        BlocSignalProvider<AuthPresenter>.value(value: widget.authPresenter),
        BlocSignalProvider<RosterPresenter>.value(
          value: widget.rosterPresenter,
        ),
        BlocSignalProvider<LessonsPresenter>.value(
          value: widget.lessonsPresenter,
        ),
        BlocSignalProvider<TestRequestPresenter>.value(
          value: widget.testRequestPresenter,
        ),
        BlocSignalProvider<SettingsPresenter>.value(
          value: widget.settingsPresenter,
        ),
      ],
      child: BlocSignalListener<AuthPresenter, AuthState>(
        listener: (_, _) => _router.refresh(),
        child: BlocSignalBuilder<SettingsPresenter, SettingsState>(
          builder: (context, settings) => MaterialApp.router(
            onGenerateTitle: (context) => context.l10n.appTitle,
            localizationsDelegates: localizationsDelegates,
            supportedLocales: AppLocalizations.supportedLocales,
            locale: appLocaleOf(settings),
            routerConfig: _router,
            debugShowCheckedModeBanner: false,
            theme: buildTheme(),
          ),
        ),
      ),
    );
  }

  @override
  void dispose() {
    _router.dispose();
    super.dispose();
  }
}

ThemeData buildTheme() {
  final colorScheme = ColorScheme.fromSeed(
    seedColor: Colors.cyan,
    brightness: Brightness.dark,
  );

  return ThemeData(
    colorScheme: colorScheme,
    useMaterial3: true,
    scaffoldBackgroundColor: colorScheme.surface,
    appBarTheme: const AppBarTheme(elevation: 0, scrolledUnderElevation: 1),
    cardTheme: CardThemeData(
      elevation: 0,
      color: colorScheme.surfaceContainerHigh,
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16)),
      clipBehavior: Clip.antiAlias,
    ),
    listTileTheme: const ListTileThemeData(
      contentPadding: EdgeInsets.symmetric(horizontal: 16, vertical: 8),
    ),
    inputDecorationTheme: InputDecorationTheme(
      filled: true,
      fillColor: colorScheme.surfaceContainerHighest.withValues(alpha: 0.5),
      contentPadding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
      border: OutlineInputBorder(
        borderRadius: BorderRadius.circular(12),
        borderSide: BorderSide.none,
      ),
    ),
    dividerTheme: DividerThemeData(
      color: colorScheme.outlineVariant.withValues(alpha: 0.4),
    ),
  );
}

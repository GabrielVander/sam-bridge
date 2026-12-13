import 'package:bloc_signals_flutter/bloc_signals_flutter.dart';
import 'package:material_ui/material_ui.dart';
import 'package:go_router/go_router.dart';
import 'package:sam_bridge/authentication/infrastructure/auth_presenter.dart';
import 'package:sam_bridge/l10n/app_localizations.dart';
import 'package:sam_bridge/l10n/l10n.dart';
import 'package:sam_bridge/rust/authentication/adapters/auth_state.dart';
import 'package:sam_bridge/settings/adapters/settings_presenter.dart';

class SettingsScreen extends StatelessWidget {
  final String versionDisplay;

  const SettingsScreen({super.key, required this.versionDisplay});

  @override
  Widget build(BuildContext context) {
    return BlocSignalBuilder<SettingsPresenter, SettingsState>(
      builder: (context, state) => ListView(
        padding: const EdgeInsets.fromLTRB(8, 8, 8, 16),
        children: [
          _header(context),
          _languages(context, state),
          _account(context),
          _about(context),
        ],
      ),
    );
  }

  Widget _header(BuildContext context) => Row(
    children: [
      IconButton(
        tooltip: context.l10n.back,
        icon: const Icon(Icons.arrow_back),
        onPressed: () => context.pop(),
      ),
      const SizedBox(width: 4),
      Text(
        context.l10n.settings,
        style: Theme.of(context).textTheme.titleMedium,
      ),
    ],
  );

  Widget _languages(BuildContext context, SettingsState state) => Card(
    child: RadioGroup<Language>(
      groupValue: state.selectedLanguage,
      onChanged: (language) =>
          context.read<SettingsPresenter>().choose(language!),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          ListTile(title: Text(context.l10n.language)),
          for (final Language language in state.languages)
            RadioListTile<Language>(
              value: language,
              title: Text(_nameOf(context, language)),
            ),
        ],
      ),
    ),
  );

  String _nameOf(BuildContext context, Language language) => switch (language) {
    SystemLanguage() => context.l10n.systemLanguage,
    SpecificLanguage(:final languageCode) => lookupAppLocalizations(
      Locale(languageCode),
    ).languageName,
  };

  Widget _account(BuildContext context) =>
      BlocSignalBuilder<AuthPresenter, AuthState>(
        builder: (context, auth) => auth.isSignedIn
            ? Card(
                child: ListTile(
                  leading: const Icon(Icons.logout),
                  title: Text(context.l10n.logOut),
                  onTap: () => context.read<AuthPresenter>().rust.signOut(),
                ),
              )
            : const SizedBox.shrink(),
      );

  Widget _about(BuildContext context) => Card(
    child: ListTile(
      title: Text(context.l10n.version),
      trailing: Text(versionDisplay),
    ),
  );
}

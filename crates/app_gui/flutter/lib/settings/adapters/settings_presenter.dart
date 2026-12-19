import 'dart:async';

import 'package:bloc_signals/bloc_signals.dart';
import 'package:equatable/equatable.dart';
import 'package:sam_bridge/settings/adapters/gateways/chosen_language.dart';

class SettingsPresenter extends CubitSignal<SettingsState> {
  final List<Language> _languages;
  final ChosenLanguageGateway _chosenLanguage;

  SettingsPresenter({
    required List<String> spokenLanguageCodes,
    required ChosenLanguageGateway chosenLanguage,
  }) : this._offering(
         _languagesOf(spokenLanguageCodes),
         chosenLanguage: chosenLanguage,
       );

  SettingsPresenter._offering(this._languages, {required this._chosenLanguage})
    : super(
        initialState: _stateOf(
          _languages,
          _languageOf(_languages, _chosenLanguage.rememberedLanguageCode),
        ),
      );

  void choose(Language language) {
    emit(_stateOf(_languages, language));
    unawaited(_chosenLanguage.remember(language.languageCode));
  }

  static List<Language> _languagesOf(List<String> spokenLanguageCodes) =>
      List.unmodifiable([
        const SystemLanguage(),
        for (final String languageCode in spokenLanguageCodes)
          SpecificLanguage(languageCode),
      ]);

  static Language _languageOf(List<Language> languages, String? languageCode) =>
      languages.firstWhere(
        (language) => language.languageCode == languageCode,
        orElse: () => const SystemLanguage(),
      );

  static SettingsState _stateOf(List<Language> languages, Language language) =>
      SettingsState(languages: languages, selectedLanguage: language);
}

final class SettingsState {
  final List<Language> languages;
  final Language selectedLanguage;

  const SettingsState({
    required this.languages,
    required this.selectedLanguage,
  });

  String? get appLanguageCode => selectedLanguage.languageCode;
}

sealed class Language extends Equatable {
  const Language();

  String? get languageCode;

  @override
  List<Object?> get props => [languageCode];
}

final class SystemLanguage extends Language {
  const SystemLanguage();

  @override
  String? get languageCode => null;
}

final class SpecificLanguage extends Language {
  @override
  final String languageCode;

  const SpecificLanguage(this.languageCode);
}

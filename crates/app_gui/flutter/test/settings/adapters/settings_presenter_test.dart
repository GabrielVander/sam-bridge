import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/settings/adapters/settings_presenter.dart';

import '../recorded_chosen_language.dart';

void main() {
  group('SettingsPresenter', () {
    test('follows the system language when none was chosen', () {
      final presenter = _presenterSpeakingEnglishAndPortuguese();

      expect(presenter.stateValue.appLanguageCode, isNull);
    });

    test('offers the system language and every spoken language', () {
      final presenter = _presenterSpeakingEnglishAndPortuguese();

      expect(presenter.stateValue.languages, const [
        SystemLanguage(),
        SpecificLanguage('en'),
        SpecificLanguage('pt'),
      ]);
      expect(presenter.stateValue.selectedLanguage, const SystemLanguage());
    });

    test('applies and selects the language the user chooses', () {
      final presenter = _presenterSpeakingEnglishAndPortuguese();

      presenter.choose(const SpecificLanguage('en'));

      expect(presenter.stateValue.appLanguageCode, 'en');
      expect(
        presenter.stateValue.selectedLanguage,
        const SpecificLanguage('en'),
      );
    });

    test('remembers the language the user chooses', () {
      final chosenLanguage = RecordedChosenLanguage();
      final presenter = _presenterSpeakingEnglishAndPortuguese(
        chosenLanguage: chosenLanguage,
      );

      presenter.choose(const SpecificLanguage('pt'));

      expect(chosenLanguage.remembered, ['pt']);
    });

    test('starts in the language the user chose before', () {
      final presenter = _presenterSpeakingEnglishAndPortuguese(
        chosenLanguage: RecordedChosenLanguage(rememberedLanguageCode: 'en'),
      );

      expect(presenter.stateValue.appLanguageCode, 'en');
      expect(
        presenter.stateValue.selectedLanguage,
        const SpecificLanguage('en'),
      );
    });

    test('forgets the chosen language when the user goes back to the system '
        'language', () {
      final chosenLanguage = RecordedChosenLanguage(
        rememberedLanguageCode: 'en',
      );
      final presenter = _presenterSpeakingEnglishAndPortuguese(
        chosenLanguage: chosenLanguage,
      );

      presenter.choose(const SystemLanguage());

      expect(presenter.stateValue.appLanguageCode, isNull);
      expect(chosenLanguage.remembered, [null]);
    });

    test('follows the system language when the remembered one is no longer '
        'spoken', () {
      final presenter = _presenterSpeakingEnglishAndPortuguese(
        chosenLanguage: RecordedChosenLanguage(rememberedLanguageCode: 'fr'),
      );

      expect(presenter.stateValue.appLanguageCode, isNull);
      expect(presenter.stateValue.selectedLanguage, const SystemLanguage());
    });
  });
}

SettingsPresenter _presenterSpeakingEnglishAndPortuguese({
  RecordedChosenLanguage? chosenLanguage,
}) => SettingsPresenter(
  spokenLanguageCodes: const ['en', 'pt'],
  chosenLanguage: chosenLanguage ?? RecordedChosenLanguage(),
);

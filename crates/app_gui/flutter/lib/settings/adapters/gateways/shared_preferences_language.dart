import 'package:sam_bridge/settings/adapters/gateways/language.dart';
import 'package:shared_preferences/shared_preferences.dart';

const String _languageKey = 'settings.language';

final class SharedPreferencesLanguage implements LanguageGateway {
  final SharedPreferencesWithCache _preferences;

  const SharedPreferencesLanguage._(this._preferences);

  static Future<SharedPreferencesLanguage> load() async =>
      SharedPreferencesLanguage._(
        await SharedPreferencesWithCache.create(
          cacheOptions: const SharedPreferencesWithCacheOptions(
            allowList: {_languageKey},
          ),
        ),
      );

  @override
  String? get rememberedLanguageCode => _preferences.getString(_languageKey);

  @override
  Future<void> remember(String? languageCode) => switch (languageCode) {
    final String chosen => _preferences.setString(_languageKey, chosen),
    null => _preferences.remove(_languageKey),
  };
}

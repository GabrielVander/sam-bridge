import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/settings/adapters/gateways/shared_preferences_chosen_language.dart';
import 'package:shared_preferences_platform_interface/in_memory_shared_preferences_async.dart';
import 'package:shared_preferences_platform_interface/shared_preferences_async_platform_interface.dart';

void main() {
  setUp(() {
    SharedPreferencesAsyncPlatform.instance =
        InMemorySharedPreferencesAsync.empty();
  });

  test('remembers no language before one is chosen', () async {
    final language = await SharedPreferencesChosenLanguage.load();

    expect(language.rememberedLanguageCode, isNull);
  });

  test('remembers the chosen language in the next run', () async {
    final firstRun = await SharedPreferencesChosenLanguage.load();
    await firstRun.remember('pt');

    final nextRun = await SharedPreferencesChosenLanguage.load();

    expect(nextRun.rememberedLanguageCode, 'pt');
  });

  test('forgets the chosen language once the system language is chosen '
      'again', () async {
    final firstRun = await SharedPreferencesChosenLanguage.load();
    await firstRun.remember('pt');
    await firstRun.remember(null);

    final nextRun = await SharedPreferencesChosenLanguage.load();

    expect(nextRun.rememberedLanguageCode, isNull);
  });
}

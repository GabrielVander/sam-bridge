import 'package:sam_bridge/settings/adapters/gateways/chosen_language.dart';

final class RecordedChosenLanguage implements ChosenLanguageGateway {
  @override
  final String? rememberedLanguageCode;
  final List<String?> remembered = [];

  RecordedChosenLanguage({this.rememberedLanguageCode});

  @override
  Future<void> remember(String? languageCode) async =>
      remembered.add(languageCode);
}

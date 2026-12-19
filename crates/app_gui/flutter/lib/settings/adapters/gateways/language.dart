/// Where the language the user chose is kept between runs of the app.
abstract interface class LanguageGateway {
  String? get rememberedLanguageCode;

  Future<void> remember(String languageCode);
}

/// Where the language the user chose is kept between runs of the app.
abstract interface class ChosenLanguageGateway {
  String? get rememberedLanguageCode;

  /// A null [languageCode] stands for the system language, so the chosen one
  /// is forgotten.
  Future<void> remember(String? languageCode);
}

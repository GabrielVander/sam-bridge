import 'package:sam_bridge/rust/api/authentication.dart';

typedef LoginUseCase = Future<LoginOutcomeDto> Function({
  required String email,
  required String password,
});

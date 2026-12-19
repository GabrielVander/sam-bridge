import 'dart:typed_data';

/// Where a finished document leaves the app.
abstract interface class DocumentOutletGateway {
  Future<void> print(Uint8List pdf, {required String fileName});

  Future<void> share(Uint8List pdf, {required String fileName});
}

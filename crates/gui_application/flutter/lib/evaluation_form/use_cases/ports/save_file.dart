import 'dart:typed_data';

/// Offers [bytes] to the user under [suggestedName] and tells whether they kept
/// the file, as opposed to dismissing the dialog.
typedef SaveFile = Future<bool> Function({
  required String suggestedName,
  required Uint8List bytes,
});

import 'dart:typed_data';

import 'package:printing/printing.dart';
import 'package:sam_bridge/test_request/adapters/gateways/document_outlet.dart';

/// Prints through the system print dialog and shares through the platform's
/// share sheet (on Linux, the default PDF viewer).
final class PrintingDocumentOutlet implements DocumentOutletGateway {
  const PrintingDocumentOutlet();

  @override
  Future<void> print(Uint8List pdf, {required String fileName}) async {
    await Printing.layoutPdf(
      onLayout: (_) => pdf,
      name: fileName,
      dynamicLayout: false,
    );
  }

  @override
  Future<void> share(Uint8List pdf, {required String fileName}) async {
    await Printing.sharePdf(bytes: pdf, filename: fileName);
  }
}

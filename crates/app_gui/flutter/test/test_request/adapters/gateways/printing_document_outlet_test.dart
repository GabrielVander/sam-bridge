import 'dart:typed_data';
import 'dart:ui' show Rect;

import 'package:flutter_test/flutter_test.dart';
import 'package:pdf/pdf.dart';
import 'package:plugin_platform_interface/plugin_platform_interface.dart';
import 'package:printing/printing.dart';
// printing does not export its platform interface, the seam it gives tests.
// ignore: implementation_imports
import 'package:printing/src/interface.dart';
import 'package:sam_bridge/test_request/adapters/gateways/printing_document_outlet.dart';

final Uint8List _pdf = Uint8List.fromList(const [37, 80, 68, 70]);
const String _fileName = 'Pedido de teste - Maria Silva.pdf';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();
  late RecordingPrintingPlatform platform;

  setUp(() {
    final PrintingPlatform original = PrintingPlatform.instance;
    platform = RecordingPrintingPlatform();
    PrintingPlatform.instance = platform;
    addTearDown(() => PrintingPlatform.instance = original);
  });

  test('prints the typeset pages as they are, under the file name', () async {
    await const PrintingDocumentOutlet().print(_pdf, fileName: _fileName);

    expect(
      (
        await platform.printed!.layout(PdfPageFormat.letter),
        platform.printed!.name,
        platform.printed!.relaidOut,
      ),
      (_pdf, _fileName, false),
    );
  });

  test('shares the typeset form under the file name', () async {
    await const PrintingDocumentOutlet().share(_pdf, fileName: _fileName);

    expect(platform.shared, [(_pdf, _fileName)]);
  });
}

final class RecordingPrintingPlatform extends PrintingPlatform
    with MockPlatformInterfaceMixin {
  ({LayoutCallback layout, String name, bool relaidOut})? printed;
  final List<(Uint8List, String)> shared = [];

  @override
  Future<bool> layoutPdf(
    Printer? printer,
    LayoutCallback onLayout,
    String name,
    PdfPageFormat format,
    bool dynamicLayout,
    bool usePrinterSettings,
    OutputType outputType,
    bool forceCustomPrintPaper,
    bool windowsModernDialog,
  ) async {
    printed = (
      layout: (format) => onLayout(format),
      name: name,
      relaidOut: dynamicLayout,
    );
    return true;
  }

  @override
  Future<bool> sharePdf(
    Uint8List bytes,
    String filename,
    Rect bounds,
    String? subject,
    String? body,
    List<String>? emails,
  ) async {
    shared.add((bytes, filename));
    return true;
  }

  @override
  dynamic noSuchMethod(Invocation invocation) =>
      throw UnimplementedError('${invocation.memberName}');
}

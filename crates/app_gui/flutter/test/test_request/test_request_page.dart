import 'dart:typed_data';

import 'package:bloc_signals_flutter/bloc_signals_flutter.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:sam_bridge/rust/lessons/adapters/lessons_state.dart';
import 'package:sam_bridge/rust/test_request/adapters/test_request_state.dart';
import 'package:sam_bridge/test_request/infrastructure/test_request_presenter.dart';
import 'package:sam_bridge/test_request/infrastructure/test_request_screen.dart';
import 'package:sam_bridge/test_request/adapters/gateways/document_outlet.dart';

import '../l10n/localized_app.dart';
import 'fake_test_request_bridge.dart';

/// Shows the test request of the student 500132, whose drafts Rust answers
/// with the next of [states].
Future<FakeTestRequestBridge> pumpTestRequest(
  WidgetTester tester, {
  List<TestRequestState>? states,
  DocumentOutletGateway? outlet,
}) async {
  final bridge = FakeTestRequestBridge(states ?? [editing()]);
  // Every test shows the same preview bytes, and a preview already decoded by an
  // earlier test drops out of the semantics tree the tests find it in.
  tester.binding.imageCache.clear();
  tester.view.physicalSize = desktop;
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);

  await tester.pumpWidget(
    BlocSignalProvider<TestRequestPresenter>.value(
      value: testRequestPresenterOver(bridge),
      child: localizedApp(
        home: TestRequestScreen(
          studentId: '500132',
          outlet: outlet ?? RecordingOutlet(),
        ),
      ),
    ),
  );
  await tester.pumpAndSettle();
  return bridge;
}

/// Wide enough to show the form beside its preview.
const Size desktop = Size(1280, 900);

TestRequestState editing({TestRequestDto? request}) => TestRequestState.editing(
  request: request ?? drafted(),
  pdf: typesetPdf,
  preview: transparentPixel,
  fileName: 'Pedido de teste - Maria Silva.pdf',
);

TestRequestDto drafted({
  RequestKindDto? kind = RequestKindDto.youthMeeting,
  String changedFrom = '',
}) => TestRequestDto(
  date: const DateDto(year: 2026, month: 12, day: 17),
  locality: 'Campinas',
  student: 'Maria Silva',
  congregation: 'Jardim Esperança',
  instrument: 'Violino',
  method: 'Laoureux 1',
  kind: kind,
  changedFrom: changedFrom,
  changedTo: '',
);

extension Revision on TestRequestDto {
  TestRequestDto revisedAs({
    String? locality,
    String? student,
    String? congregation,
    String? instrument,
    String? method,
    RequestKindDto? kind,
    String? changedFrom,
    String? changedTo,
  }) => TestRequestDto(
    date: date,
    locality: locality ?? this.locality,
    student: student ?? this.student,
    congregation: congregation ?? this.congregation,
    instrument: instrument ?? this.instrument,
    method: method ?? this.method,
    kind: kind ?? this.kind,
    changedFrom: changedFrom ?? this.changedFrom,
    changedTo: changedTo ?? this.changedTo,
  );
}

/// Remembers every document it was handed and how.
class RecordingOutlet implements DocumentOutletGateway {
  final List<(String, Uint8List, String)> handed = [];

  @override
  Future<void> print(Uint8List pdf, {required String fileName}) async =>
      handed.add(('print', pdf, fileName));

  @override
  Future<void> share(Uint8List pdf, {required String fileName}) async =>
      handed.add(('share', pdf, fileName));
}

final Uint8List typesetPdf = Uint8List.fromList(const [1, 2, 3]);

final Uint8List transparentPixel = Uint8List.fromList(const [
  0x89,
  0x50,
  0x4E,
  0x47,
  0x0D,
  0x0A,
  0x1A,
  0x0A,
  0x00,
  0x00,
  0x00,
  0x0D,
  0x49,
  0x48,
  0x44,
  0x52,
  0x00,
  0x00,
  0x00,
  0x01,
  0x00,
  0x00,
  0x00,
  0x01,
  0x08,
  0x06,
  0x00,
  0x00,
  0x00,
  0x1F,
  0x15,
  0xC4,
  0x89,
  0x00,
  0x00,
  0x00,
  0x0D,
  0x49,
  0x44,
  0x41,
  0x54,
  0x78,
  0x9C,
  0x63,
  0x00,
  0x01,
  0x00,
  0x00,
  0x05,
  0x00,
  0x01,
  0x0D,
  0x0A,
  0x2D,
  0xB4,
  0x00,
  0x00,
  0x00,
  0x00,
  0x49,
  0x45,
  0x4E,
  0x44,
  0xAE,
  0x42,
  0x60,
  0x82,
]);

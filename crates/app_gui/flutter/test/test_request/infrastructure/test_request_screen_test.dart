import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:sam_bridge/design_system/infrastructure/loading_indicator.dart';
import 'package:sam_bridge/rust/errors/adapters/error_report.dart';
import 'package:sam_bridge/rust/lessons/adapters/lessons_state.dart';
import 'package:sam_bridge/rust/test_request/adapters/test_request_state.dart';

import '../test_request_page.dart';

const TestRequestState _failure = TestRequestState.failure(
  report: ErrorReportDto(kind: ErrorKindDto.network, details: 'offline'),
);

final TestRequestDto _change = drafted(
  kind: RequestKindDto.instrumentChange,
  changedFrom: 'Violino',
);

void main() {
  testWidgets('drafts the request of the student it is for', (tester) async {
    final bridge = await pumpTestRequest(tester);

    expect(bridge.drafted, ['500132']);
  });

  testWidgets('says why the request could not be drafted', (tester) async {
    await pumpTestRequest(tester, states: [_failure]);

    expect(
      find.textContaining('Não foi possível conectar ao SAM'),
      findsOneWidget,
    );
  });

  testWidgets('drafts again when retrying after a failure', (tester) async {
    final bridge = await pumpTestRequest(tester, states: [_failure, editing()]);

    await tester.tap(find.text('Tentar novamente'));
    await tester.pumpAndSettle();

    expect(bridge.drafted, ['500132', '500132']);
  });

  testWidgets('shows that the request is being drafted', (tester) async {
    await pumpTestRequest(
      tester,
      states: [_failure, const TestRequestState.drafting()],
    );

    await tester.tap(find.text('Tentar novamente'));
    await tester.pump();
    await tester.pump();

    expect(find.byType(LoadingIndicator), findsOneWidget);
  });

  testWidgets('shows every field of the drafted request with its form', (
    tester,
  ) async {
    final semantics = tester.ensureSemantics();
    await pumpTestRequest(tester);

    expect(
      {
        for (final label in [
          'Localidade',
          'Nome',
          'Comum congregação',
          'Instrumento',
          'Método do instrumento',
        ])
          label: textIn(label),
      },
      {
        'Localidade': 'Campinas',
        'Nome': 'Maria Silva',
        'Comum congregação': 'Jardim Esperança',
        'Instrumento': 'Violino',
        'Método do instrumento': 'Laoureux 1',
      },
    );
    expect(find.text('17/12/2026'), findsOneWidget);
    expect(find.bySemanticsLabel('Pré-visualização do pedido'), findsOneWidget);
    semantics.dispose();
  });

  for (final (label, revision) in <(String, TestRequestDto)>[
    ('Localidade', drafted().revisedAs(locality: 'Typed')),
    ('Nome', drafted().revisedAs(student: 'Typed')),
    ('Comum congregação', drafted().revisedAs(congregation: 'Typed')),
    ('Instrumento', drafted().revisedAs(instrument: 'Typed')),
    ('Método do instrumento', drafted().revisedAs(method: 'Typed')),
  ]) {
    testWidgets('sends the request revised as typed in $label', (tester) async {
      final bridge = await pumpTestRequest(tester);

      await tester.enterText(find.widgetWithText(TextField, label), 'Typed');

      expect(bridge.revised, [revision]);
    });
  }

  for (final (label, revision) in <(String, TestRequestDto)>[
    ('De', _change.revisedAs(changedFrom: 'Typed')),
    ('Para', _change.revisedAs(changedTo: 'Typed')),
  ]) {
    testWidgets('sends the instrument change revised as typed in $label', (
      tester,
    ) async {
      final bridge = await pumpTestRequest(
        tester,
        states: [editing(request: _change)],
      );

      await tester.enterText(find.widgetWithText(TextField, label), 'Typed');

      expect(bridge.revised, [revision]);
    });
  }

  testWidgets('sends each revision with every earlier one', (tester) async {
    final bridge = await pumpTestRequest(tester);

    await tester.enterText(
      find.widgetWithText(TextField, 'Nome'),
      'Maria S. Silva',
    );
    await tester.enterText(
      find.widgetWithText(TextField, 'Localidade'),
      'Sumaré',
    );

    expect(
      bridge.revised.last,
      drafted().revisedAs(student: 'Maria S. Silva', locality: 'Sumaré'),
    );
  });

  testWidgets('sends the request kind chosen', (tester) async {
    final bridge = await pumpTestRequest(tester);

    await tester.tap(find.text('Teste para Culto Oficial'));
    await tester.pumpAndSettle();

    expect(bridge.revised, [
      drafted().revisedAs(kind: RequestKindDto.officialService),
    ]);
  });

  testWidgets('sends no request kind once the chosen one is tapped again', (
    tester,
  ) async {
    final bridge = await pumpTestRequest(tester);

    await tester.tap(find.text('Teste para Reunião de Jovens e Menores'));
    await tester.pumpAndSettle();

    expect(bridge.revised.single.kind, isNull);
  });

  testWidgets('asks which instruments change only for an instrument change', (
    tester,
  ) async {
    await pumpTestRequest(tester);

    expect(find.widgetWithText(TextField, 'De'), findsNothing);

    await tester.tap(find.text('Teste para troca de instrumento'));
    await tester.pumpAndSettle();

    expect(find.widgetWithText(TextField, 'De'), findsOneWidget);
    expect(find.widgetWithText(TextField, 'Para'), findsOneWidget);
  });

  testWidgets('shows where an instrument change starts from', (tester) async {
    await pumpTestRequest(tester, states: [editing(request: _change)]);

    expect(textIn('De'), 'Violino');
  });

  testWidgets('sends the date picked for the request', (tester) async {
    final bridge = await pumpTestRequest(tester);

    await tester.tap(find.text('17/12/2026'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('20'));
    await tester.tap(find.text('OK'));
    await tester.pumpAndSettle();

    expect(
      bridge.revised.single.date,
      const DateDto(year: 2026, month: 12, day: 20),
    );
  });

  for (final (button, way) in [
    ('Imprimir', 'print'),
    ('Compartilhar', 'share'),
  ]) {
    testWidgets('hands the typeset form over when tapping $button', (
      tester,
    ) async {
      final outlet = RecordingOutlet();
      await pumpTestRequest(tester, outlet: outlet);

      await tester.tap(find.text(button));
      await tester.pumpAndSettle();

      expect(outlet.handed, [
        (way, typesetPdf, 'Pedido de teste - Maria Silva.pdf'),
      ]);
    });
  }
}

String textIn(String label) => fieldLabelled(label).controller!.text;

TextField fieldLabelled(String label) =>
    find.widgetWithText(TextField, label).evaluate().single.widget as TextField;

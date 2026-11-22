import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/design_system/infrastructure/info_chip.dart';

import '../../support/builders.dart';

void main() {
  testWidgets('InfoChip shows its label', (tester) async {
    await pumpInApp(tester, const InfoChip(label: 'Fase 2'));

    expect(find.text('Fase 2'), findsOneWidget);
  });
}

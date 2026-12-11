import 'package:material_ui/material_ui.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/lessons.dart';

void main() {
  group('StudentScreen header', () {
    testWidgets('shows the student name after the list link', (tester) async {
      await pumpStudent(tester, studentName: 'Jane Doe');

      expect(find.text('Lista de alunos'), findsOneWidget);
      expect(find.text('Jane Doe'), findsOneWidget);
    });

    testWidgets('shows no name when there is none', (tester) async {
      await pumpStudent(tester);

      expect(find.text('Lista de alunos'), findsOneWidget);
      expect(find.byIcon(Icons.chevron_right), findsNothing);
    });

    testWidgets('shows no name when it is empty', (tester) async {
      await pumpStudent(tester, studentName: '');

      expect(find.byIcon(Icons.chevron_right), findsNothing);
    });
  });
}

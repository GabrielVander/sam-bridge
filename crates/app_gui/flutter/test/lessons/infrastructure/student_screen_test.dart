import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import '../student_page.dart';

void main() {
  testWidgets('loads the student the page is for', (tester) async {
    final loaded = await pumpStudent(tester);

    expect(loaded, ['500132']);
  });

  group('the header of a student page', () {
    testWidgets('shows the student name after the list link', (tester) async {
      await pumpStudent(tester, studentName: 'Jane Doe');

      expect(find.text('Lista de alunos'), findsOneWidget);
      expect(nameSeparator, findsOneWidget);
      expect(find.text('Jane Doe'), findsOneWidget);
    });

    testWidgets('shows no name when there is none', (tester) async {
      await pumpStudent(tester);

      expect(find.text('Lista de alunos'), findsOneWidget);
      expect(nameSeparator, findsNothing);
    });

    testWidgets('shows no name when it is empty', (tester) async {
      await pumpStudent(tester, studentName: '');

      expect(nameSeparator, findsNothing);
    });
  });
}

Finder get nameSeparator => find.byIcon(Icons.chevron_right);

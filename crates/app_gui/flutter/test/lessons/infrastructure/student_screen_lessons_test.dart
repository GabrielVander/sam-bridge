import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_reason.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';
import 'package:sam_bridge/lessons/use_cases/ports/clef.dart';
import 'package:sam_bridge/lessons/use_cases/ports/retrieve_student_lessons_use_case.dart';

import '../../l10n/localized_app.dart';
import '../student_page.dart';

void main() {
  group('the lessons of a student', () {
    testWidgets('shows every detail of a complete lesson', (tester) async {
      await pumpStudentWithMsa(tester, [completeLesson()]);

      expect(find.text('01/02/2024'), findsOneWidget);
      expect(find.text('Fase 2'), findsOneWidget);
      expect(find.text('Pág. 10'), findsOneWidget);
      expect(find.text('Lição 3'), findsOneWidget);
      expect(find.text('Clave: Sol'), findsOneWidget);
      expect(find.text('Escalas maiores'), findsOneWidget);
      expect(find.text('Maria Souza'), findsOneWidget);
    });

    testWidgets('shows a range from its first to its last', (tester) async {
      await pumpStudentWithMsa(tester, [
        const Lesson(phase: Range('3.4', '4.1')),
      ]);

      expect(find.text('Fase 3.4 - 4.1'), findsOneWidget);
    });

    const clefNames = {Clef.g: 'Sol', Clef.c: 'Dó', Clef.f: 'Fá'};

    for (final MapEntry(key: clef, value: name) in clefNames.entries) {
      testWidgets('names the ${clef.name} clef', (tester) async {
        await pumpStudentWithMsa(tester, [Lesson(clef: clef)]);

        expect(find.text('Clave: $name'), findsOneWidget);
      });
    }

    testWidgets('shows a lesson in English', (tester) async {
      await pumpStudentWithMsa(tester, [
        completeLesson(),
      ], locale: const Locale('en'));

      expect(find.text('2/1/2024'), findsOneWidget);
      expect(find.text('Phase 2'), findsOneWidget);
      expect(find.text('p. 10'), findsOneWidget);
      expect(find.text('Lesson 3'), findsOneWidget);
      expect(find.text('G clef'), findsOneWidget);
    });

    testWidgets('shows a dash when the date is unknown', (tester) async {
      await pumpStudentWithMsa(tester, [const Lesson()]);

      expect(find.text('—'), findsOneWidget);
    });

    testWidgets('shows only the date of a lesson with nothing else recorded', (
      tester,
    ) async {
      await pumpStudentWithMsa(tester, [Lesson(date: DateTime(2024, 2, 1))]);

      expect(find.text('01/02/2024'), findsOneWidget);
      expect(find.textContaining('Fase'), findsNothing);
      expect(find.textContaining('Pág.'), findsNothing);
      expect(find.textContaining('Lição'), findsNothing);
      expect(find.textContaining('Clave'), findsNothing);
      expect(_textsInTheLessonCardOf('01/02/2024'), findsOneWidget);
    });

    testWidgets('shows only the parts of the notes that exist', (tester) async {
      await pumpStudentWithMsa(tester, [Lesson(description: 'Escalas')]);

      expect(find.text('Escalas'), findsOneWidget);
      expect(find.textContaining('Clave'), findsNothing);
    });

    testWidgets('shows the instructor even without a clef or description', (
      tester,
    ) async {
      await pumpStudentWithMsa(tester, [Lesson(instructor: 'Maria Souza')]);

      expect(find.text('Maria Souza'), findsOneWidget);
    });

    testWidgets('names the method book the lesson was recorded in', (
      tester,
    ) async {
      await pumpStudentWithMethod(tester, [
        Lesson(method: 'MÉTODO CCB - SCHIMOLL - VIOLINO'),
      ]);

      expect(find.text('MÉTODO CCB - SCHIMOLL - VIOLINO'), findsOneWidget);
    });

    testWidgets('tells MSA lessons apart from method lessons by icon', (
      tester,
    ) async {
      await pumpStudent(
        tester,
        lessons: [
          LessonsRetrieved(
            StudentLessons(msa: [const Lesson()], method: [const Lesson()]),
          ),
        ],
      );
      expect(msaMark, findsOneWidget);
      expect(methodMark, findsNothing);

      await openMethodTab(tester);

      expect(methodMark, findsOneWidget);
      expect(msaMark, findsNothing);
    });

    testWidgets('lists every lesson in the order given', (tester) async {
      await pumpStudentWithMsa(tester, [
        Lesson(date: DateTime(2024, 2, 1)),
        Lesson(date: DateTime(2024, 2, 8)),
      ]);

      expect(
        tester.getTopLeft(find.text('01/02/2024')).dy,
        lessThan(tester.getTopLeft(find.text('08/02/2024')).dy),
      );
    });

    testWidgets('explains that there are no MSA lessons yet', (tester) async {
      await pumpStudentWithMsa(tester, []);

      expect(find.text('Nenhuma lição aprovada registrada.'), findsOneWidget);
    });

    testWidgets('explains that there are no method lessons yet', (
      tester,
    ) async {
      await pumpStudentWithMethod(tester, []);

      expect(find.text('Nenhuma lição de método registrada.'), findsOneWidget);
    });

    testWidgets('explains a failure of an unknown kind generically', (
      tester,
    ) async {
      await pumpStudent(
        tester,
        lessons: [
          RetrieveStudentLessonsFailed(
            ErrorReport(reason: ErrorReason.generic, details: 'boom'),
          ),
        ],
      );

      expect(find.text('Algo deu errado. Tente novamente.'), findsOneWidget);
    });

    testWidgets('loads the lessons again when retrying after a failure', (
      tester,
    ) async {
      await pumpStudent(
        tester,
        lessons: [
          RetrieveStudentLessonsFailed(
            ErrorReport(
              reason: ErrorReason.network,
              details: 'connection refused',
            ),
          ),
          const LessonsRetrieved(StudentLessons()),
        ],
      );
      expect(find.text('Tentar novamente'), findsOneWidget);

      await tester.tap(find.text('Tentar novamente'));
      await tester.pumpAndSettle();

      expect(find.text('Tentar novamente'), findsNothing);
      expect(find.text('MSA (0)'), findsOneWidget);
    });
  });
}

Future<void> pumpStudentWithMsa(
  WidgetTester tester,
  List<Lesson> msa, {
  Locale locale = portuguese,
}) => pumpStudent(
  tester,
  lessons: [LessonsRetrieved(StudentLessons(msa: msa))],
  locale: locale,
);

Lesson completeLesson() => Lesson(
  date: DateTime(2024, 2, 1),
  phase: const Range('2', '2'),
  page: const Range('10', '10'),
  lesson: const Range('3', '3'),
  clef: Clef.g,
  description: 'Escalas maiores',
  instructor: 'Maria Souza',
);

Finder _textsInTheLessonCardOf(String date) => find.descendant(
  of: find.ancestor(of: find.text(date), matching: find.byType(Card)),
  matching: find.byType(Text),
);

Future<void> pumpStudentWithMethod(
  WidgetTester tester,
  List<Lesson> method,
) async {
  await pumpStudent(
    tester,
    lessons: [LessonsRetrieved(StudentLessons(method: method))],
  );
  await openMethodTab(tester);
}

Future<void> openMethodTab(WidgetTester tester) async {
  await tester.tap(find.textContaining('Método ('));
  await tester.pumpAndSettle();
}

Finder get msaMark => find.byIcon(Icons.menu_book);

Finder get methodMark => find.byIcon(Icons.music_note);

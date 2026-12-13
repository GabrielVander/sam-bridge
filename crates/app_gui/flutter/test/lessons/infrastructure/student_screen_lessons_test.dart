import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:sam_bridge/rust/errors/adapters/error_report.dart';
import 'package:sam_bridge/rust/lessons/adapters/lessons_state.dart';

import '../../l10n/localized_app.dart';
import '../student_page.dart';

void main() {
  group('the lessons of a student', () {
    testWidgets('shows every detail of a complete lesson', (tester) async {
      await pumpStudentWithMsa(tester, [completeLesson]);

      expect(find.text('01/02/2024'), findsOneWidget);
      expect(find.text('Fase 2'), findsOneWidget);
      expect(find.text('Pág. 10'), findsOneWidget);
      expect(find.text('Lição 3'), findsOneWidget);
      expect(find.text('Clave: Sol'), findsOneWidget);
      expect(find.text('Escalas maiores'), findsOneWidget);
      expect(find.text('Maria Souza'), findsOneWidget);
    });

    testWidgets('shows a range from its first to its last', (tester) async {
      await pumpStudentWithMsa(tester, [lesson(phase: '3.4 - 4.1')]);

      expect(find.text('Fase 3.4 - 4.1'), findsOneWidget);
    });

    const clefNames = {ClefDto.g: 'Sol', ClefDto.c: 'Dó', ClefDto.f: 'Fá'};

    for (final MapEntry(key: clef, value: name) in clefNames.entries) {
      testWidgets('names the ${clef.name} clef', (tester) async {
        await pumpStudentWithMsa(tester, [lesson(clef: clef, hasNotes: true)]);

        expect(find.text('Clave: $name'), findsOneWidget);
      });
    }

    testWidgets('shows a lesson in English', (tester) async {
      await pumpStudentWithMsa(tester, [
        completeLesson,
      ], locale: const Locale('en'));

      expect(find.text('2/1/2024'), findsOneWidget);
      expect(find.text('Phase 2'), findsOneWidget);
      expect(find.text('p. 10'), findsOneWidget);
      expect(find.text('Lesson 3'), findsOneWidget);
      expect(find.text('G clef'), findsOneWidget);
    });

    testWidgets('shows a dash when the date is unknown', (tester) async {
      await pumpStudentWithMsa(tester, [lesson()]);

      expect(find.text('—'), findsOneWidget);
    });

    testWidgets('shows only the date of a lesson with nothing else recorded', (
      tester,
    ) async {
      await pumpStudentWithMsa(tester, [
        lesson(date: const DateDto(year: 2024, month: 2, day: 1)),
      ]);

      expect(find.text('01/02/2024'), findsOneWidget);
      expect(find.textContaining('Fase'), findsNothing);
      expect(find.textContaining('Pág.'), findsNothing);
      expect(find.textContaining('Lição'), findsNothing);
      expect(find.textContaining('Clave'), findsNothing);
      expect(_textsInTheLessonCardOf('01/02/2024'), findsOneWidget);
    });

    testWidgets('shows only the parts of the notes that exist', (tester) async {
      await pumpStudentWithMsa(tester, [
        lesson(description: 'Escalas', hasNotes: true),
      ]);

      expect(find.text('Escalas'), findsOneWidget);
      expect(find.textContaining('Clave'), findsNothing);
    });

    testWidgets('shows the instructor even without a clef or description', (
      tester,
    ) async {
      await pumpStudentWithMsa(tester, [
        lesson(instructor: 'Maria Souza', hasNotes: true),
      ]);

      expect(find.text('Maria Souza'), findsOneWidget);
    });

    testWidgets('names the method book the lesson was recorded in', (
      tester,
    ) async {
      await pumpStudentWithMethod(tester, [
        lesson(method: 'MÉTODO CCB - SCHIMOLL - VIOLINO'),
      ]);

      expect(find.text('MÉTODO CCB - SCHIMOLL - VIOLINO'), findsOneWidget);
    });

    testWidgets('tells MSA lessons apart from method lessons by icon', (
      tester,
    ) async {
      await pumpStudent(
        tester,
        states: [
          loaded(
            msa: [lesson()],
            method: [lesson(kind: LessonKindDto.method)],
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
        lesson(date: const DateDto(year: 2024, month: 2, day: 1)),
        lesson(date: const DateDto(year: 2024, month: 2, day: 8)),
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
        states: [
          const LessonsState.failure(
            report: ErrorReportDto(kind: ErrorKindDto.unknown, details: 'boom'),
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
        states: [
          const LessonsState.failure(
            report: ErrorReportDto(
              kind: ErrorKindDto.network,
              details: 'connection refused',
            ),
          ),
          loaded(),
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
  List<LessonItemDto> msa, {
  Locale locale = portuguese,
}) => pumpStudent(
  tester,
  states: [loaded(msa: msa)],
  locale: locale,
);

final LessonItemDto completeLesson = lesson(
  date: const DateDto(year: 2024, month: 2, day: 1),
  phase: '2',
  page: '10',
  number: '3',
  clef: ClefDto.g,
  description: 'Escalas maiores',
  instructor: 'Maria Souza',
  hasNotes: true,
);

LessonItemDto lesson({
  LessonKindDto kind = LessonKindDto.msa,
  DateDto? date,
  String phase = '',
  String page = '',
  String number = '',
  ClefDto? clef,
  String description = '',
  String instructor = '',
  String method = '',
  bool hasNotes = false,
}) => LessonItemDto(
  kind: kind,
  date: date,
  phase: phase,
  page: page,
  lesson: number,
  clef: clef,
  description: description,
  instructor: instructor,
  method: method,
  hasNotes: hasNotes,
);

Finder _textsInTheLessonCardOf(String date) => find.descendant(
  of: find.ancestor(of: find.text(date), matching: find.byType(Card)),
  matching: find.byType(Text),
);

Future<void> pumpStudentWithMethod(
  WidgetTester tester,
  List<LessonItemDto> method,
) async {
  await pumpStudent(tester, states: [loaded(method: method)]);
  await openMethodTab(tester);
}

Future<void> openMethodTab(WidgetTester tester) async {
  await tester.tap(find.textContaining('Método ('));
  await tester.pumpAndSettle();
}

Finder get msaMark => find.byIcon(Icons.menu_book);

Finder get methodMark => find.byIcon(Icons.music_note);

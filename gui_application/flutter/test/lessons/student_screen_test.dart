import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_application/rust/api/evaluation_form.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/errors.dart';
import '../support/evaluation_form.dart';
import '../support/lessons.dart';
import '../support/pending.dart';

void main() {
  group('StudentScreen evaluation form', () {
    testWidgets('offers the form even when the lessons cannot be loaded', (
      tester,
    ) async {
      await pumpStudent(
        tester,
        lessons: [lessonsFailed(networkFailure('offline'))],
      );

      expect(find.byTooltip('Gerar ficha de avaliação'), findsOneWidget);
    });

    testWidgets('confirms the form was saved', (tester) async {
      String? requestedStudent;
      await pumpStudent(
        tester,
        evaluationFormPresenter: fakeEvaluationFormPresenter(
          generate: ({required studentId}) async {
            requestedStudent = studentId;
            return formGenerated();
          },
        ),
      );

      await tester.tap(find.byTooltip('Gerar ficha de avaliação'));
      await tester.pumpAndSettle();

      expect(requestedStudent, '500132');
      expect(find.text('Ficha de avaliação salva'), findsOneWidget);
    });

    testWidgets('confirms in English too', (tester) async {
      await pumpStudent(tester, locale: const Locale('en'));

      await tester.tap(find.byTooltip('Generate evaluation form'));
      await tester.pumpAndSettle();

      expect(find.text('Evaluation form saved'), findsOneWidget);
    });

    testWidgets('confirms nothing when the dialog is dismissed', (
      tester,
    ) async {
      await pumpStudent(
        tester,
        evaluationFormPresenter: fakeEvaluationFormPresenter(
          save: ({required suggestedName, required bytes}) async => false,
        ),
      );

      await tester.tap(find.byTooltip('Gerar ficha de avaliação'));
      await tester.pumpAndSettle();

      expect(find.text('Ficha de avaliação salva'), findsNothing);
    });

    testWidgets('accepts one press at a time while generating', (tester) async {
      final form = Pending<GenerateEvaluationFormOutcomeDto>();
      var generations = 0;
      await pumpStudent(
        tester,
        evaluationFormPresenter: fakeEvaluationFormPresenter(
          generate: ({required studentId}) {
            generations++;
            return form.future;
          },
        ),
      );

      await tester.tap(find.byTooltip('Gerar ficha de avaliação'));
      await tester.pump();
      await tester.tap(
        find.byTooltip('Gerar ficha de avaliação'),
        warnIfMissed: false,
      );
      await tester.pump();

      expect(generations, 1);

      form.complete(formGenerated());
      await tester.pumpAndSettle();
    });

    testWidgets('explains a failure, with the details', (tester) async {
      await pumpStudent(
        tester,
        evaluationFormPresenter: fakeEvaluationFormPresenter(
          generate: ({required studentId}) async =>
              formFailed(sessionExpiredFailure('signed out')),
        ),
      );

      await tester.tap(find.byTooltip('Gerar ficha de avaliação'));
      await tester.pumpAndSettle();

      expect(find.text('Sua sessão expirou. Entre novamente.'), findsOneWidget);
      expect(find.text('Detalhes técnicos'), findsOneWidget);
    });

    testWidgets('retrying from the failure generates the form again', (
      tester,
    ) async {
      final outcomes = [formFailed(networkFailure('offline')), formGenerated()];
      await pumpStudent(
        tester,
        evaluationFormPresenter: fakeEvaluationFormPresenter(
          generate: ({required studentId}) async => outcomes.removeAt(0),
        ),
      );

      await tester.tap(find.byTooltip('Gerar ficha de avaliação'));
      await tester.pumpAndSettle();
      await tester.tap(find.text('Tentar novamente'));
      await tester.pumpAndSettle();

      expect(find.text('Ficha de avaliação salva'), findsOneWidget);
    });

    testWidgets('opening a student abandons a form still being generated', (
      tester,
    ) async {
      final form = Pending<GenerateEvaluationFormOutcomeDto>();
      var generations = 0;
      final presenter = fakeEvaluationFormPresenter(
        generate: ({required studentId}) {
          generations++;
          return form.future;
        },
      );
      unawaited(presenter.generate('another student'));

      await tester.pumpWidget(const SizedBox.shrink());
      await pumpStudentWhileGenerating(tester, presenter);
      await tester.tap(find.byTooltip('Gerar ficha de avaliação'));
      await tester.pump();

      expect(generations, 2);

      form.complete(formGenerated());
      await tester.pumpAndSettle();
    });
  });

  group('StudentScreen progress', () {
    testWidgets('explains that the student has no instrument yet', (
      tester,
    ) async {
      await pumpStudent(tester, progress: noInstrumentAssigned());

      expect(
        find.text(
          'Instrumento ainda não definido para este aluno no SAM. '
          'O progresso não pode ser calculado.',
        ),
        findsOneWidget,
      );
    });

    testWidgets('shows the level SAM wrote when it is not recognised', (
      tester,
    ) async {
      await pumpStudent(tester, progress: levelNotRecognized('EXÓTICO'));

      expect(find.text('nível não reconhecido'), findsOneWidget);
      expect(find.text('Valor: EXÓTICO'), findsOneWidget);
    });

    testWidgets('explains that progress is only for musicians', (tester) async {
      await pumpStudent(tester, progress: notAMusician());

      expect(
        find.text(
          'O progresso só é calculado para músicos; '
          'este aluno tem outra função no SAM.',
        ),
        findsOneWidget,
      );
    });

    testWidgets('explains why progress is unavailable, with the details', (
      tester,
    ) async {
      await pumpStudent(
        tester,
        progress: progressFailed(sessionExpiredFailure('Session expired')),
      );

      expect(
        find.text(
          'Progresso indisponível. Sua sessão expirou. Entre novamente.',
        ),
        findsOneWidget,
      );
      expect(find.text('Detalhes técnicos'), findsOneWidget);
    });

    testWidgets('explains why progress is unavailable in English', (
      tester,
    ) async {
      await pumpStudent(
        tester,
        progress: progressFailed(sessionExpiredFailure('Session expired')),
        locale: const Locale('en'),
      );

      expect(
        find.text(
          'Progress unavailable. '
          'Your session has expired. Please sign in again.',
        ),
        findsOneWidget,
      );
    });
  });

  group('StudentScreen checkpoints', () {
    testWidgets('shows every level, marking the one ready for the exam', (
      tester,
    ) async {
      await pumpStudent(
        tester,
        progress: progressAssessed(
          progressAssessment(
            checkpoints: [
              achievedCheckpoint(Levels.youthService),
              readyForExamCheckpoint(Levels.officialService),
              pendingCheckpoint(Levels.officialized),
            ],
            nextLevel: Levels.officialService,
          ),
        ),
      );

      expect(find.text('Reunião de Jovens e Menores'), findsOneWidget);
      expect(
        find.byTooltip('Culto Oficial - pronto para a prova'),
        findsOneWidget,
      );
      expect(find.text('Oficialização'), findsOneWidget);
    });

    testWidgets('marks an achieved level as achieved', (tester) async {
      await pumpStudent(
        tester,
        progress: progressAssessed(
          progressAssessment(
            checkpoints: [achievedCheckpoint(Levels.youthService)],
            nextLevel: Levels.officialService,
          ),
        ),
      );

      expect(find.byTooltip('Reunião de Jovens e Menores'), findsOneWidget);
      expect(find.byIcon(Icons.check_circle), findsOneWidget);
    });
  });

  group('StudentScreen lessons', () {
    testWidgets('shows the date, a phase range and a single page', (
      tester,
    ) async {
      await pumpStudent(
        tester,
        lessons: [
          lessonsRetrieved(
            studentLessons(
              msa: [
                lesson(
                  id: '1',
                  date: (2025, 9, 9),
                  phase: ('3.4', '4.1'),
                  page: ('38', '38'),
                ),
              ],
            ),
          ),
        ],
      );

      expect(find.text('09/09/2025'), findsOneWidget);
      expect(find.text('Fase 3.4 - 4.1'), findsOneWidget);
      expect(find.text('Pág. 38'), findsOneWidget);
    });

    testWidgets('explains a failure of an unknown kind generically', (
      tester,
    ) async {
      await pumpStudent(
        tester,
        lessons: [lessonsFailed(unknownFailure('boom'))],
      );

      expect(find.text('Algo deu errado. Tente novamente.'), findsOneWidget);
    });

    testWidgets('loads the lessons again when retrying after a failure', (
      tester,
    ) async {
      await pumpStudent(
        tester,
        lessons: [lessonsFailed(networkFailure('connection refused'))],
      );
      expect(find.text('Tentar novamente'), findsOneWidget);

      await tester.tap(find.text('Tentar novamente'));
      await tester.pumpAndSettle();

      expect(find.text('Tentar novamente'), findsNothing);
      expect(find.text('MSA (0)'), findsOneWidget);
    });
  });
}

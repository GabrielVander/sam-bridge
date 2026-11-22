import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/evaluation_form/adapters/evaluation_form_presenter.dart';

import '../../support/errors.dart';
import '../../support/evaluation_form.dart';
import '../../support/lessons.dart';

const String _generateTooltip = 'Gerar ficha de avaliação';

final Finder _methodField = find.widgetWithText(TextFormField, 'Método');

void main() {
  group('StudentScreen evaluation form', () {
    testWidgets('offers the form even when the lessons cannot be loaded', (
      tester,
    ) async {
      await pumpStudent(
        tester,
        lessons: [lessonsFailed(networkFailure('offline'))],
      );

      expect(find.byTooltip(_generateTooltip), findsOneWidget);
    });

    testWidgets('opens on today with the suggested test type', (tester) async {
      final received = _ReceivedForm();
      await pumpStudent(tester, evaluationFormPresenter: received.presenter());

      await _openOptions(tester);

      expect(find.text('07/11/2026'), findsOneWidget);

      await _confirm(tester);

      expect(received.studentId, '500132');
      expect(received.date, (2026, 11, 7));
      expect(received.evaluation, testEvaluation(TestTypes.officialService));
    });

    testWidgets('offers the suggested method, which reaches the form', (
      tester,
    ) async {
      final received = _ReceivedForm(methodName: 'GALLI');
      await pumpStudent(tester, evaluationFormPresenter: received.presenter());

      await _openOptions(tester);

      expect(find.text('GALLI'), findsOneWidget);

      await _confirm(tester);

      expect(
        received.evaluation,
        testEvaluation(TestTypes.officialService, methodName: 'GALLI'),
      );
    });

    testWidgets('the method can be corrected before generating', (
      tester,
    ) async {
      final received = _ReceivedForm(methodName: 'GALLI');
      await pumpStudent(tester, evaluationFormPresenter: received.presenter());

      await _openOptions(tester);
      await tester.enterText(_methodField, 'PARÉS');
      await tester.pump();
      await _confirm(tester);

      expect(
        received.evaluation,
        testEvaluation(TestTypes.officialService, methodName: 'PARÉS'),
      );
    });

    testWidgets('the method cannot be edited for an msa conclusion', (
      tester,
    ) async {
      final received = _ReceivedForm(methodName: 'GALLI');
      await pumpStudent(tester, evaluationFormPresenter: received.presenter());

      await _openOptions(tester);
      await _tapOption(tester, 'Conclusão MSA');

      expect(tester.widget<TextFormField>(_methodField).enabled, isFalse);

      await _confirm(tester);

      expect(received.evaluation, msaConclusionEvaluation);
    });

    testWidgets('generates for the chosen date', (tester) async {
      final received = _ReceivedForm();
      await pumpStudent(tester, evaluationFormPresenter: received.presenter());

      await _openOptions(tester);
      await tester.tap(find.text('Data do teste'));
      await tester.pumpAndSettle();
      await tester.tap(find.text('25'));
      await tester.tap(find.text('OK'));
      await tester.pumpAndSettle();

      expect(find.text('25/11/2026'), findsOneWidget);

      await _confirm(tester);

      expect(received.date, (2026, 11, 25));
    });

    testWidgets('generates for the chosen test type, practical only', (
      tester,
    ) async {
      final received = _ReceivedForm();
      await pumpStudent(tester, evaluationFormPresenter: received.presenter());

      await _openOptions(tester);
      await _tapOption(tester, 'Oficialização');
      await _tapOption(tester, 'Somente Prática Instrumental');
      await _confirm(tester);

      expect(
        received.evaluation,
        testEvaluation(TestTypes.officialization, practicalOnly: true),
      );
    });

    testWidgets('an msa conclusion cannot be marked practical only', (
      tester,
    ) async {
      final received = _ReceivedForm();
      await pumpStudent(tester, evaluationFormPresenter: received.presenter());

      await _openOptions(tester);
      await _tapOption(tester, 'Somente Prática Instrumental');
      await _tapOption(tester, 'Conclusão MSA');
      await _tapOption(tester, 'Somente Prática Instrumental');
      await _confirm(tester);

      expect(received.evaluation, msaConclusionEvaluation);
    });

    testWidgets('with no suggestion, a type must be chosen first', (
      tester,
    ) async {
      final received = _ReceivedForm(suggestion: null);
      await pumpStudent(tester, evaluationFormPresenter: received.presenter());

      await _openOptions(tester);
      await tester.tap(find.text('Gerar'));
      await tester.pump();

      expect(received.studentId, isNull);

      await _tapOption(tester, 'Troca');
      await _confirm(tester);

      expect(received.evaluation, testEvaluation(TestTypes.exchange));
    });

    testWidgets('cancelling generates nothing', (tester) async {
      final received = _ReceivedForm();
      await pumpStudent(tester, evaluationFormPresenter: received.presenter());

      await _openOptions(tester);
      await tester.tap(find.text('Cancelar'));
      await tester.pumpAndSettle();

      expect(received.studentId, isNull);
      expect(find.text('Ficha de avaliação salva'), findsNothing);
    });

    testWidgets('confirms the form was saved', (tester) async {
      await pumpStudent(tester);

      await _openOptions(tester);
      await _confirm(tester);

      expect(find.text('Ficha de avaliação salva'), findsOneWidget);
    });

    testWidgets('works in English too', (tester) async {
      await pumpStudent(tester, locale: const Locale('en'));

      await tester.tap(find.byTooltip('Generate evaluation form'));
      await tester.pumpAndSettle();

      expect(find.text('Official Service'), findsOneWidget);
      expect(find.text('Instrument change'), findsOneWidget);
      expect(find.text('Instrumental practice only'), findsOneWidget);
      expect(find.text('Test date'), findsOneWidget);
      expect(find.text('Test type'), findsOneWidget);
      expect(find.text('Method'), findsOneWidget);

      await tester.tap(find.text('Generate'));
      await tester.pumpAndSettle();

      expect(find.text('Evaluation form saved'), findsOneWidget);
    });

    testWidgets('confirms nothing when the save dialog is dismissed', (
      tester,
    ) async {
      await pumpStudent(
        tester,
        evaluationFormPresenter: fakeEvaluationFormPresenter(
          save: ({required suggestedName, required bytes}) async => false,
        ),
      );

      await _openOptions(tester);
      await _confirm(tester);

      expect(find.text('Ficha de avaliação salva'), findsNothing);
    });

    testWidgets('accepts one press at a time while preparing', (tester) async {
      final suggestion = pendingSuggestion();
      var suggestions = 0;
      await pumpStudent(
        tester,
        evaluationFormPresenter: fakeEvaluationFormPresenter(
          suggest: ({required studentId}) {
            suggestions++;
            return suggestion.future;
          },
        ),
      );

      await tester.tap(find.byTooltip(_generateTooltip));
      await tester.pump();
      await tester.tap(find.byTooltip(_generateTooltip), warnIfMissed: false);
      await tester.pump();

      expect(suggestions, 1);

      suggestion.complete(testTypeSuggested(null));
      await tester.pumpAndSettle();
    });

    testWidgets('explains a failed suggestion, with the details', (
      tester,
    ) async {
      await pumpStudent(
        tester,
        evaluationFormPresenter: fakeEvaluationFormPresenter(
          suggest: ({required studentId}) async =>
              suggestionFailed(sessionExpiredFailure('signed out')),
        ),
      );

      await tester.tap(find.byTooltip(_generateTooltip));
      await tester.pumpAndSettle();

      expect(find.text('Sua sessão expirou. Entre novamente.'), findsOneWidget);
      expect(find.text('Detalhes técnicos'), findsOneWidget);
    });

    testWidgets('retrying a failed generation does not ask again', (
      tester,
    ) async {
      final outcomes = [formFailed(networkFailure('offline')), formGenerated()];
      await pumpStudent(
        tester,
        evaluationFormPresenter: fakeEvaluationFormPresenter(
          generate: ({
            required studentId,
            required testDate,
            required evaluation,
          }) async => outcomes.removeAt(0),
        ),
      );

      await _openOptions(tester);
      await _confirm(tester);
      await tester.tap(find.text('Tentar novamente'));
      await tester.pumpAndSettle();

      expect(find.text('Gerar'), findsNothing);
      expect(find.text('Ficha de avaliação salva'), findsOneWidget);
    });

    testWidgets('opening a student abandons a form still being prepared', (
      tester,
    ) async {
      final suggestion = pendingSuggestion();
      var suggestions = 0;
      final presenter = fakeEvaluationFormPresenter(
        suggest: ({required studentId}) {
          suggestions++;
          return suggestion.future;
        },
      );
      unawaited(presenter.prepare('another student'));

      await pumpStudentWhileGenerating(tester, presenter);
      await tester.tap(find.byTooltip(_generateTooltip));
      await tester.pump();

      expect(suggestions, 2);

      suggestion.complete(testTypeSuggested(null));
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

Future<void> _openOptions(WidgetTester tester) async {
  await tester.tap(find.byTooltip(_generateTooltip));
  await tester.pumpAndSettle();
}

Future<void> _tapOption(WidgetTester tester, String label) async {
  await tester.ensureVisible(find.text(label));
  await tester.pumpAndSettle();
  await tester.tap(find.text(label));
  await tester.pump();
}

Future<void> _confirm(WidgetTester tester) async {
  await tester.tap(find.text('Gerar'));
  await tester.pumpAndSettle();
}

final class _ReceivedForm {
  final Object? suggestion;
  final String? methodName;
  String? studentId;
  (int, int, int)? date;
  Object? evaluation;

  _ReceivedForm({this.suggestion = TestTypes.officialService, this.methodName});

  EvaluationFormPresenter presenter() => fakeEvaluationFormPresenterSuggesting(
    suggestion,
    methodName: methodName,
    generate:
        ({required studentId, required testDate, required evaluation}) async {
          this.studentId = studentId;
          date = (testDate.year, testDate.month, testDate.day);
          this.evaluation = evaluation;
          return formGenerated();
        },
  );
}

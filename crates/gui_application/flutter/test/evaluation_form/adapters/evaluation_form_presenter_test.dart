import 'dart:typed_data';

import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/errors/adapters/error_reason.dart';
import 'package:sam_bridge/evaluation_form/adapters/evaluation_form_choices.dart';
import 'package:sam_bridge/evaluation_form/adapters/evaluation_form_presenter.dart';

import '../../support/errors.dart';
import '../../support/evaluation_form.dart';

final DateTime _chosenDate = DateTime(2026, 12, 5);

void main() {
  group('EvaluationFormPresenter preparing', () {
    test('starts idle', () {
      expect(
        fakeEvaluationFormPresenter().stateValue,
        isA<EvaluationFormIdle>(),
      );
    });

    test('is preparing until the suggestion arrives', () async {
      final suggestion = pendingSuggestion();
      final presenter = fakeEvaluationFormPresenter(
        suggest: ({required studentId}) => suggestion.future,
      );

      final preparation = presenter.prepare('500132');
      expect(presenter.stateValue, isA<EvaluationFormPreparing>());

      suggestion.complete(testTypeSuggested(null));
      await preparation;
    });

    test('offers today and the suggestion of the given student', () async {
      final suggestions = {
        TestTypes.youthService: EvaluationOption.youthService,
        TestTypes.officialService: EvaluationOption.officialService,
        TestTypes.officialization: EvaluationOption.officialization,
        TestTypes.exchange: EvaluationOption.exchange,
        TestTypes.returning: EvaluationOption.returning,
      };

      for (final MapEntry(key: testType, value: option)
          in suggestions.entries) {
        String? requestedStudent;
        final presenter = fakeEvaluationFormPresenter(
          suggest: ({required studentId}) async {
            requestedStudent = studentId;
            return testTypeSuggested(testType);
          },
        );

        await presenter.prepare('500132');

        final state = presenter.stateValue as EvaluationFormChoosing;
        expect(requestedStudent, '500132');
        expect(state.testDate, formToday);
        expect(state.option, option);
      }
    });

    test('offers the suggested method', () async {
      final presenter = fakeEvaluationFormPresenter(
        suggest: ({required studentId}) async =>
            testTypeSuggested(null, methodName: 'GALLI'),
      );

      await presenter.prepare('500132');

      expect(
        (presenter.stateValue as EvaluationFormChoosing).methodName,
        'GALLI',
      );
    });

    test('offers a blank method when none is suggested', () async {
      final presenter = fakeEvaluationFormPresenter(
        suggest: ({required studentId}) async => testTypeSuggested(null),
      );

      await presenter.prepare('500132');

      expect((presenter.stateValue as EvaluationFormChoosing).methodName, '');
    });

    test('offers nothing selected when there is no suggestion', () async {
      final presenter = fakeEvaluationFormPresenter(
        suggest: ({required studentId}) async => testTypeSuggested(null),
      );

      await presenter.prepare('500132');

      expect((presenter.stateValue as EvaluationFormChoosing).option, isNull);
    });

    test('reports a failed suggestion, and retrying prepares again', () async {
      final outcomes = [
        suggestionFailed(sessionExpiredFailure('signed out')),
        testTypeSuggested(null),
      ];
      final presenter = fakeEvaluationFormPresenter(
        suggest: ({required studentId}) async => outcomes.removeAt(0),
      );

      await presenter.prepare('500132');

      final state = presenter.stateValue as EvaluationFormFailed;
      expect(state.report.reason, ErrorReason.sessionExpired);
      expect(state.report.details, 'signed out');

      await state.retry();

      expect(presenter.stateValue, isA<EvaluationFormChoosing>());
    });

    test('reports a suggestion that threw', () async {
      final presenter = fakeEvaluationFormPresenter(
        suggest: ({required studentId}) async =>
            throw StateError('bridge down'),
      );

      await presenter.prepare('500132');

      expect(presenter.stateValue, isA<EvaluationFormFailed>());
    });

    test(
      'reset() returns to idle and ignores the suggestion in flight',
      () async {
        final suggestion = pendingSuggestion();
        final presenter = fakeEvaluationFormPresenter(
          suggest: ({required studentId}) => suggestion.future,
        );

        final preparation = presenter.prepare('500132');
        presenter.reset();
        expect(presenter.stateValue, isA<EvaluationFormIdle>());

        suggestion.complete(testTypeSuggested(null));
        await preparation;

        expect(presenter.stateValue, isA<EvaluationFormIdle>());
      },
    );
  });

  group('EvaluationFormPresenter generating', () {
    test('is generating until the form is ready', () async {
      final form = pendingForm();
      final presenter = fakeEvaluationFormPresenter(
        generate: ({
          required studentId,
          required testDate,
          required evaluation,
        }) => form.future,
      );

      final generation = presenter.generate('500132', _choices());
      expect(presenter.stateValue, isA<EvaluationFormGenerating>());

      form.complete(formGenerated());
      await generation;
    });

    test('sends the student, date and choices to the generator', () async {
      String? requestedStudent;
      (int, int, int)? requestedDate;
      Object? requestedEvaluation;
      final presenter = fakeEvaluationFormPresenter(
        generate:
            ({
              required studentId,
              required testDate,
              required evaluation,
            }) async {
              requestedStudent = studentId;
              requestedDate = (testDate.year, testDate.month, testDate.day);
              requestedEvaluation = evaluation;
              return formGenerated();
            },
      );

      await presenter.generate(
        '500132',
        _choices(
          option: EvaluationOption.exchange,
          practicalOnly: true,
          methodName: 'GALLI',
        ),
      );

      expect(requestedStudent, '500132');
      expect(requestedDate, (2026, 12, 5));
      expect(
        requestedEvaluation,
        testEvaluation(
          TestTypes.exchange,
          practicalOnly: true,
          methodName: 'GALLI',
        ),
      );
    });

    test('offers the generated form to save and reports it saved', () async {
      String? savedName;
      Uint8List? savedBytes;
      final presenter = fakeEvaluationFormPresenter(
        generate: ({
          required studentId,
          required testDate,
          required evaluation,
        }) async => formGenerated(fileName: 'ANA - FICHA.pdf'),
        save: ({required suggestedName, required bytes}) async {
          savedName = suggestedName;
          savedBytes = bytes;
          return true;
        },
      );

      await presenter.generate('500132', _choices());

      expect(savedName, 'ANA - FICHA.pdf');
      expect(savedBytes, formBytes);
      expect(presenter.stateValue, isA<EvaluationFormSaved>());
    });

    test('every option reaches the form as its evaluation', () async {
      final evaluations = {
        EvaluationOption.youthService: testEvaluation(TestTypes.youthService),
        EvaluationOption.officialService: testEvaluation(
          TestTypes.officialService,
        ),
        EvaluationOption.officialization: testEvaluation(
          TestTypes.officialization,
        ),
        EvaluationOption.exchange: testEvaluation(TestTypes.exchange),
        EvaluationOption.returning: testEvaluation(TestTypes.returning),
        EvaluationOption.msaConclusion: msaConclusionEvaluation,
      };

      for (final MapEntry(key: option, value: expected)
          in evaluations.entries) {
        Object? received;
        final presenter = fakeEvaluationFormPresenter(
          generate:
              ({
                required studentId,
                required testDate,
                required evaluation,
              }) async {
                received = evaluation;
                return formGenerated();
              },
        );

        await presenter.generate('500132', _choices(option: option));

        expect(received, expected);
      }
    });

    test('proceeding with choices generates the form', () async {
      final presenter = fakeEvaluationFormPresenter();

      await presenter.proceed('500132', _choices());

      expect(presenter.stateValue, isA<EvaluationFormSaved>());
    });

    test('proceeding without choices returns to idle', () async {
      final presenter = fakeEvaluationFormPresenter();
      await presenter.prepare('500132');

      await presenter.proceed('500132', null);

      expect(presenter.stateValue, isA<EvaluationFormIdle>());
    });

    test('goes back to idle when the save dialog is dismissed', () async {
      final presenter = fakeEvaluationFormPresenter(
        save: ({required suggestedName, required bytes}) async => false,
      );

      await presenter.generate('500132', _choices());

      expect(presenter.stateValue, isA<EvaluationFormIdle>());
    });

    test('retrying a failed generation keeps the choices', () async {
      final dates = <int>[];
      final outcomes = [formFailed(networkFailure('offline')), formGenerated()];
      final presenter = fakeEvaluationFormPresenter(
        generate:
            ({
              required studentId,
              required testDate,
              required evaluation,
            }) async {
              dates.add(testDate.day);
              return outcomes.removeAt(0);
            },
      );

      await presenter.generate('500132', _choices());
      await (presenter.stateValue as EvaluationFormFailed).retry();

      expect(dates, [5, 5]);
      expect(presenter.stateValue, isA<EvaluationFormSaved>());
    });

    test(
      'reports a form that could not be generated by a thrown error',
      () async {
        final presenter = fakeEvaluationFormPresenter(
          generate: ({
            required studentId,
            required testDate,
            required evaluation,
          }) async => throw StateError('bridge down'),
        );

        await presenter.generate('500132', _choices());

        expect(presenter.stateValue, isA<EvaluationFormFailed>());
      },
    );

    test('reports a file that could not be saved', () async {
      final presenter = fakeEvaluationFormPresenter(
        save: ({required suggestedName, required bytes}) async =>
            throw StateError('disk full'),
      );

      await presenter.generate('500132', _choices());

      final state = presenter.stateValue as EvaluationFormFailed;
      expect(state.report.details, contains('disk full'));
    });

    test('reset() ignores the generation in flight', () async {
      final form = pendingForm();
      final presenter = fakeEvaluationFormPresenter(
        generate: ({
          required studentId,
          required testDate,
          required evaluation,
        }) => form.future,
      );

      final generation = presenter.generate('500132', _choices());
      presenter.reset();

      form.complete(formFailed(networkFailure('offline')));
      await generation;

      expect(presenter.stateValue, isA<EvaluationFormIdle>());
    });
  });
}

EvaluationFormChoices _choices({
  EvaluationOption option = EvaluationOption.officialService,
  bool practicalOnly = false,
  String methodName = '',
}) => EvaluationFormChoices(
  testDate: _chosenDate,
  option: option,
  practicalOnly: practicalOnly,
  methodName: methodName,
);

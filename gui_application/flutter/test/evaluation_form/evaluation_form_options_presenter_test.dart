import 'package:flutter_application/evaluation_form/evaluation_form_choices.dart';
import 'package:flutter_application/evaluation_form/evaluation_form_options_presenter.dart';
import 'package:flutter_test/flutter_test.dart';

final DateTime _today = DateTime(2026, 11, 7);

void main() {
  group('EvaluationFormOptionsPresenter', () {
    test('starts from the given date and option, as a full test', () {
      final view = _presenter(EvaluationOption.officialService).stateValue;

      expect(view.testDate, _today);
      expect(view.option, EvaluationOption.officialService);
      expect(view.practicalOnly, isFalse);
    });

    test('nothing can be confirmed until an option is chosen', () {
      expect(_presenter(null).stateValue.choices, isNull);
    });

    test('confirms the chosen date and option', () {
      final presenter = _presenter(null);
      final picked = DateTime(2026, 12, 25);

      presenter.chooseDate(picked);
      presenter.chooseOption(EvaluationOption.exchange);

      final choices = presenter.stateValue.choices!;
      expect(choices.testDate, picked);
      expect(choices.option, EvaluationOption.exchange);
      expect(choices.practicalOnly, isFalse);
    });

    test('dismissing the date picker keeps the date', () {
      final presenter = _presenter(null);

      presenter.chooseDate(null);

      expect(presenter.stateValue.testDate, _today);
    });

    test('a test can be practical only', () {
      final presenter = _presenter(EvaluationOption.officialService);

      presenter.choosePracticalOnly(true);

      expect(presenter.stateValue.practicalOnly, isTrue);
      expect(presenter.stateValue.choices!.practicalOnly, isTrue);
    });

    test('an msa conclusion cannot be practical only', () {
      final presenter = _presenter(EvaluationOption.officialService);
      expect(presenter.stateValue.practicalOnlyAvailable, isTrue);

      presenter.choosePracticalOnly(true);
      presenter.chooseOption(EvaluationOption.msaConclusion);

      expect(presenter.stateValue.practicalOnlyAvailable, isFalse);
      expect(presenter.stateValue.practicalOnly, isFalse);
    });

    test('changing test type keeps practical only', () {
      final presenter = _presenter(EvaluationOption.officialService);

      presenter.choosePracticalOnly(true);
      presenter.chooseOption(EvaluationOption.officialization);

      expect(presenter.stateValue.practicalOnly, isTrue);
    });
  });
}

EvaluationFormOptionsPresenter _presenter(EvaluationOption? option) =>
    EvaluationFormOptionsPresenter(testDate: _today, option: option);

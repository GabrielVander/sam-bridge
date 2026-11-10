import 'dart:typed_data';

import 'package:flutter_application/evaluation_form/evaluation_form_presenter.dart';
import 'package:flutter_application/evaluation_form/ports/generate_evaluation_form_use_case.dart';
import 'package:flutter_application/evaluation_form/ports/save_file.dart';
import 'package:flutter_application/evaluation_form/ports/suggest_evaluation_defaults_use_case.dart';
import 'package:flutter_application/rust/api/error_report.dart';
import 'package:flutter_application/rust/api/evaluation_form.dart';

import 'pending.dart';

final Uint8List formBytes = Uint8List.fromList([1, 2, 3]);

final DateTime formToday = DateTime(2026, 11, 7);

abstract final class TestTypes {
  static const youthService = TestTypeDto.youthService;
  static const officialService = TestTypeDto.officialService;
  static const officialization = TestTypeDto.officialization;
  static const exchange = TestTypeDto.exchange;
  static const returning = TestTypeDto.return_;
}

EvaluationDto testEvaluation(
  TestTypeDto testType, {
  bool practicalOnly = false,
  String methodName = '',
}) => EvaluationDto.test(
  testType: testType,
  practicalOnly: practicalOnly,
  methodName: methodName,
);

const EvaluationDto msaConclusionEvaluation = EvaluationDto.msaConclusion();

GenerateEvaluationFormOutcomeDto formGenerated({
  String fileName = 'form.pdf',
}) => GenerateEvaluationFormOutcomeDto.success(
  fileName: fileName,
  pdfBytes: formBytes,
);

GenerateEvaluationFormOutcomeDto formFailed(ErrorReportDto report) =>
    GenerateEvaluationFormOutcomeDto.failure(report: report);

SuggestEvaluationDefaultsOutcomeDto testTypeSuggested(
  TestTypeDto? testType, {
  String? methodName,
}) => SuggestEvaluationDefaultsOutcomeDto.success(
  testType: testType,
  methodName: methodName,
);

SuggestEvaluationDefaultsOutcomeDto suggestionFailed(ErrorReportDto report) =>
    SuggestEvaluationDefaultsOutcomeDto.failure(report: report);

Pending<GenerateEvaluationFormOutcomeDto> pendingForm() => Pending();

Pending<SuggestEvaluationDefaultsOutcomeDto> pendingSuggestion() => Pending();

EvaluationFormPresenter fakeEvaluationFormPresenter({
  SuggestEvaluationDefaultsUseCase? suggest,
  GenerateEvaluationFormUseCase? generate,
  SaveFile? save,
}) => EvaluationFormPresenter(
  suggestEvaluationDefaults:
      suggest ??
      ({required studentId}) async =>
          testTypeSuggested(TestTypes.officialService),
  generateEvaluationForm:
      generate ??
      ({required studentId, required testDate, required evaluation}) async =>
          formGenerated(),
  saveFile: save ?? ({required suggestedName, required bytes}) async => true,
  today: () => formToday,
);

EvaluationFormPresenter fakeEvaluationFormPresenterSuggesting(
  Object? suggestion, {
  String? methodName,
  required GenerateEvaluationFormUseCase generate,
}) => fakeEvaluationFormPresenter(
  suggest: ({required studentId}) async =>
      testTypeSuggested(suggestion as TestTypeDto?, methodName: methodName),
  generate: generate,
);

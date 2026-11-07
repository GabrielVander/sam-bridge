import 'dart:typed_data';

import 'package:flutter_application/evaluation_form/evaluation_form_presenter.dart';
import 'package:flutter_application/evaluation_form/ports/generate_evaluation_form_use_case.dart';
import 'package:flutter_application/evaluation_form/ports/save_file.dart';
import 'package:flutter_application/rust/api/error_report.dart';
import 'package:flutter_application/rust/api/evaluation_form.dart';

final Uint8List formBytes = Uint8List.fromList([1, 2, 3]);

GenerateEvaluationFormOutcomeDto formGenerated({
  String fileName = 'form.pdf',
}) => GenerateEvaluationFormOutcomeDto.success(
  fileName: fileName,
  pdfBytes: formBytes,
);

GenerateEvaluationFormOutcomeDto formFailed(ErrorReportDto report) =>
    GenerateEvaluationFormOutcomeDto.failure(report: report);

EvaluationFormPresenter fakeEvaluationFormPresenter({
  GenerateEvaluationFormUseCase? generate,
  SaveFile? save,
}) => EvaluationFormPresenter(
  generateEvaluationForm:
      generate ?? ({required studentId}) async => formGenerated(),
  saveFile: save ?? ({required suggestedName, required bytes}) async => true,
);

import 'package:bloc_signals/bloc_signals.dart';
import 'package:flutter_application/errors/error_report.dart';
import 'package:flutter_application/errors/error_report_mapper.dart';
import 'package:flutter_application/evaluation_form/ports/generate_evaluation_form_use_case.dart';
import 'package:flutter_application/evaluation_form/ports/save_file.dart';
import 'package:flutter_application/rust/api/evaluation_form.dart';

class EvaluationFormPresenter extends CubitSignal<EvaluationFormState> {
  final GenerateEvaluationFormUseCase _generateEvaluationForm;
  final SaveFile _saveFile;
  int _latestGeneration = 0;

  EvaluationFormPresenter({
    required this._generateEvaluationForm,
    required this._saveFile,
  }) : super(initialState: const EvaluationFormIdle());

  void reset() {
    _latestGeneration++;
    emit(const EvaluationFormIdle());
  }

  Future<void> generate(String studentId) async {
    final int thisGeneration = ++_latestGeneration;
    void emitIfLatest(EvaluationFormState state) {
      if (thisGeneration == _latestGeneration) emit(state);
    }

    emit(const EvaluationFormGenerating());
    try {
      final outcome = await _generateEvaluationForm(studentId: studentId);

      switch (outcome) {
        case GenerateEvaluationFormOutcomeDto_Success(
          :final fileName,
          :final pdfBytes,
        ):
          final bool saved = await _saveFile(
            suggestedName: fileName,
            bytes: pdfBytes,
          );
          emitIfLatest(
            saved ? const EvaluationFormSaved() : const EvaluationFormIdle(),
          );
        case GenerateEvaluationFormOutcomeDto_Failure(:final report):
          emitIfLatest(
            EvaluationFormFailed(ErrorReportMapper.toViewModel(report)),
          );
      }
    } catch (e) {
      emitIfLatest(EvaluationFormFailed(ErrorReportMapper.fromThrown(e)));
    }
  }
}

sealed class EvaluationFormState {
  const EvaluationFormState();
}

final class EvaluationFormIdle extends EvaluationFormState {
  const EvaluationFormIdle();
}

final class EvaluationFormGenerating extends EvaluationFormState {
  const EvaluationFormGenerating();
}

final class EvaluationFormSaved extends EvaluationFormState {
  const EvaluationFormSaved();
}

final class EvaluationFormFailed extends EvaluationFormState {
  final ErrorReport report;
  const EvaluationFormFailed(this.report);
}

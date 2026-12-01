import 'package:bloc_signals/bloc_signals.dart';
import 'package:sam_bridge/errors/adapters/error_report.dart';
import 'package:sam_bridge/errors/adapters/error_report_mapper.dart';
import 'package:sam_bridge/evaluation_form/adapters/evaluation_form_choices.dart';
import 'package:sam_bridge/evaluation_form/adapters/evaluation_form_mapper.dart';
import 'package:sam_bridge/evaluation_form/use_cases/ports/generate_evaluation_form_use_case.dart';
import 'package:sam_bridge/evaluation_form/use_cases/ports/save_file.dart';
import 'package:sam_bridge/evaluation_form/use_cases/ports/suggest_evaluation_defaults_use_case.dart';
import 'package:sam_bridge/rust/api/evaluation_form.dart';

class EvaluationFormPresenter extends CubitSignal<EvaluationFormState> {
  final SuggestEvaluationDefaultsUseCase _suggestEvaluationDefaults;
  final GenerateEvaluationFormUseCase _generateEvaluationForm;
  final SaveFile _saveFile;
  final DateTime Function() _today;
  int _latestRun = 0;

  EvaluationFormPresenter({
    required this._suggestEvaluationDefaults,
    required this._generateEvaluationForm,
    required this._saveFile,
    required this._today,
  }) : super(initialState: const EvaluationFormIdle());

  void reset() {
    _latestRun++;
    emit(const EvaluationFormIdle());
  }

  /// Continues with the [choices] from the options dialog, or stops when it was
  /// dismissed.
  Future<void> proceed(String studentId, EvaluationFormChoices? choices) async {
    if (choices == null) {
      reset();
    } else {
      await generate(studentId, choices);
    }
  }

  Future<void> prepare(String studentId) => _run(
    progress: const EvaluationFormPreparing(),
    retry: () => prepare(studentId),
    work: (retry) async {
      final outcome = await _suggestEvaluationDefaults(studentId: studentId);

      return switch (outcome) {
        SuggestEvaluationDefaultsOutcomeDto_Success(
          :final testType,
          :final methodName,
        ) =>
          EvaluationFormChoosing(
            testDate: _today(),
            option: testType == null
                ? null
                : EvaluationFormMapper.optionOf(testType),
            methodName: methodName ?? '',
          ),
        SuggestEvaluationDefaultsOutcomeDto_Failure(:final report) =>
          EvaluationFormFailed(
            ErrorReportMapper.toViewModel(report),
            retry: retry,
          ),
      };
    },
  );

  Future<void> generate(String studentId, EvaluationFormChoices choices) =>
      _run(
        progress: const EvaluationFormGenerating(),
        retry: () => generate(studentId, choices),
        work: (retry) async {
          final outcome = await _generateEvaluationForm(
            studentId: studentId,
            testDate: EvaluationFormMapper.dateOf(choices.testDate),
            evaluation: EvaluationFormMapper.evaluationOf(choices),
          );

          return switch (outcome) {
            GenerateEvaluationFormOutcomeDto_Success(
              :final fileName,
              :final pdfBytes,
            ) =>
              await _saveFile(suggestedName: fileName, bytes: pdfBytes)
                  ? const EvaluationFormSaved()
                  : const EvaluationFormIdle(),
            GenerateEvaluationFormOutcomeDto_Failure(:final report) =>
              EvaluationFormFailed(
                ErrorReportMapper.toViewModel(report),
                retry: retry,
              ),
          };
        },
      );

  Future<void> _run({
    required EvaluationFormState progress,
    required Future<void> Function() retry,
    required Future<EvaluationFormState> Function(Future<void> Function() retry)
    work,
  }) async {
    final int thisRun = ++_latestRun;
    emit(progress);

    EvaluationFormState result;
    try {
      result = await work(retry);
    } catch (error) {
      result = EvaluationFormFailed(
        ErrorReportMapper.fromThrown(error),
        retry: retry,
      );
    }
    if (thisRun == _latestRun) emit(result);
  }
}

sealed class EvaluationFormState {
  const EvaluationFormState();
}

final class EvaluationFormIdle extends EvaluationFormState {
  const EvaluationFormIdle();
}

final class EvaluationFormPreparing extends EvaluationFormState {
  const EvaluationFormPreparing();
}

final class EvaluationFormChoosing extends EvaluationFormState {
  final DateTime testDate;
  final EvaluationOption? option;
  final String methodName;
  const EvaluationFormChoosing({
    required this.testDate,
    required this.option,
    required this.methodName,
  });
}

final class EvaluationFormGenerating extends EvaluationFormState {
  const EvaluationFormGenerating();
}

final class EvaluationFormSaved extends EvaluationFormState {
  const EvaluationFormSaved();
}

final class EvaluationFormFailed extends EvaluationFormState {
  final ErrorReport report;
  final Future<void> Function() retry;
  const EvaluationFormFailed(this.report, {required this.retry});
}

import 'package:bloc_signals_flutter/bloc_signals_flutter.dart';
import 'package:flutter/material.dart';
import 'package:flutter_application/evaluation_form/evaluation_form_presenter.dart';
import 'package:flutter_application/l10n/l10n.dart';

final class EvaluationFormButton extends StatelessWidget {
  final String studentId;

  const EvaluationFormButton({super.key, required this.studentId});

  @override
  Widget build(BuildContext context) {
    return BlocSignalBuilder<EvaluationFormPresenter, EvaluationFormState>(
      builder: (context, state) => switch (state) {
        EvaluationFormPreparing() || EvaluationFormGenerating() => IconButton(
          tooltip: context.l10n.generateEvaluationForm,
          icon: const SizedBox.square(
            dimension: 24,
            child: CircularProgressIndicator(strokeWidth: 2),
          ),
          onPressed: null,
        ),
        EvaluationFormIdle() ||
        EvaluationFormChoosing() ||
        EvaluationFormSaved() ||
        EvaluationFormFailed() => IconButton(
          tooltip: context.l10n.generateEvaluationForm,
          icon: const Icon(Icons.description_outlined),
          onPressed: () =>
              context.read<EvaluationFormPresenter>().prepare(studentId),
        ),
      },
    );
  }
}

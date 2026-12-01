import 'dart:async';

import 'package:bloc_signals_flutter/bloc_signals_flutter.dart';
import 'package:flutter/material.dart';
import 'package:sam_bridge/design_system/infrastructure/error_panel.dart';
import 'package:sam_bridge/errors/adapters/error_report.dart';
import 'package:sam_bridge/evaluation_form/adapters/evaluation_form_choices.dart';
import 'package:sam_bridge/evaluation_form/adapters/evaluation_form_presenter.dart';
import 'package:sam_bridge/evaluation_form/infrastructure/evaluation_form_options_dialog.dart';
import 'package:sam_bridge/l10n/l10n.dart';

final class EvaluationFormListener extends StatelessWidget {
  final String studentId;
  final Widget child;

  const EvaluationFormListener({
    super.key,
    required this.studentId,
    required this.child,
  });

  @override
  Widget build(BuildContext context) {
    return BlocSignalListener<EvaluationFormPresenter, EvaluationFormState>(
      listener: (context, state) =>
          _announceEvaluationForm(context, state, studentId: studentId),
      child: child,
    );
  }
}

void _announceEvaluationForm(
  BuildContext context,
  EvaluationFormState state, {
  required String studentId,
}) {
  switch (state) {
    case final EvaluationFormChoosing choosing:
      unawaited(
        _chooseEvaluationFormOptions(context, choosing, studentId: studentId),
      );
    case EvaluationFormSaved():
      ScaffoldMessenger.of(
        context,
      ).showSnackBar(SnackBar(content: Text(context.l10n.evaluationFormSaved)));
    case EvaluationFormFailed(:final report, :final retry):
      unawaited(_showEvaluationFormFailure(context, report, retry));
    case EvaluationFormIdle() ||
        EvaluationFormPreparing() ||
        EvaluationFormGenerating():
      break;
  }
}

Future<void> _chooseEvaluationFormOptions(
  BuildContext context,
  EvaluationFormChoosing choosing, {
  required String studentId,
}) async {
  final EvaluationFormPresenter presenter = context
      .read<EvaluationFormPresenter>();

  await presenter.proceed(
    studentId,
    await showDialog<EvaluationFormChoices>(
      context: context,
      builder: (_) => EvaluationFormOptionsDialog(
        testDate: choosing.testDate,
        option: choosing.option,
        methodName: choosing.methodName,
      ),
    ),
  );
}

Future<void> _showEvaluationFormFailure(
  BuildContext context,
  ErrorReport report,
  Future<void> Function() retry,
) => showDialog<void>(
  context: context,
  builder: (dialogContext) => Dialog(
    child: ErrorPanel(
      report: report,
      onRetry: () {
        Navigator.of(dialogContext).pop();
        unawaited(retry());
      },
    ),
  ),
);

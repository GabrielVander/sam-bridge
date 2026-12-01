import 'dart:async';

import 'package:bloc_signals_flutter/bloc_signals_flutter.dart';
import 'package:flutter/material.dart';
import 'package:sam_bridge/evaluation_form/adapters/evaluation_form_choices.dart';
import 'package:sam_bridge/evaluation_form/adapters/evaluation_form_options_presenter.dart';
import 'package:sam_bridge/evaluation_form/infrastructure/evaluation_option_name.dart';
import 'package:sam_bridge/l10n/l10n.dart';

final DateTime _firstSelectableDate = DateTime(2000);
final DateTime _lastSelectableDate = DateTime(2100);

final class EvaluationFormOptionsDialog extends StatefulWidget {
  final DateTime testDate;
  final EvaluationOption? option;
  final String methodName;

  const EvaluationFormOptionsDialog({
    super.key,
    required this.testDate,
    required this.option,
    required this.methodName,
  });

  @override
  State<EvaluationFormOptionsDialog> createState() => _State();
}

final class _State extends State<EvaluationFormOptionsDialog> {
  late final EvaluationFormOptionsPresenter _presenter =
      EvaluationFormOptionsPresenter(
        testDate: widget.testDate,
        option: widget.option,
        methodName: widget.methodName,
      );

  @override
  void dispose() {
    unawaited(_presenter.close());
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return BlocSignalBuilder<
      EvaluationFormOptionsPresenter,
      EvaluationFormOptionsView
    >(
      bloc: _presenter,
      builder: (context, view) => AlertDialog(
        title: Text(context.l10n.generateEvaluationForm),
        scrollable: true,
        content: SizedBox(
          width: 420,
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              _TestDateTile(
                testDate: view.testDate,
                onTap: () => unawaited(_pickDate(view.testDate)),
              ),
              ListTile(
                dense: true,
                title: Text(context.l10n.evaluationFormTestType),
              ),
              _EvaluationOptionRadios(
                selected: view.option,
                onChanged: _presenter.chooseOption,
              ),
              CheckboxListTile(
                dense: true,
                title: Text(context.l10n.evaluationFormPracticalOnly),
                value: view.practicalOnly,
                onChanged: view.practicalOnlyAvailable
                    ? _presenter.choosePracticalOnly
                    : null,
              ),
              Padding(
                padding: const EdgeInsets.fromLTRB(16, 8, 16, 0),
                child: TextFormField(
                  initialValue: view.methodName,
                  enabled: view.methodAvailable,
                  decoration: InputDecoration(
                    labelText: context.l10n.evaluationFormMethod,
                  ),
                  onChanged: _presenter.chooseMethodName,
                ),
              ),
            ],
          ),
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context),
            child: Text(context.l10n.cancel),
          ),
          FilledButton(
            onPressed: switch (view.choices) {
              final EvaluationFormChoices choices => () => Navigator.pop(
                context,
                choices,
              ),
              null => null,
            },
            child: Text(context.l10n.evaluationFormGenerate),
          ),
        ],
      ),
    );
  }

  Future<void> _pickDate(DateTime current) async {
    _presenter.chooseDate(
      await showDatePicker(
        context: context,
        initialDate: current,
        firstDate: _firstSelectableDate,
        lastDate: _lastSelectableDate,
      ),
    );
  }
}

final class _TestDateTile extends StatelessWidget {
  final DateTime testDate;
  final VoidCallback onTap;

  const _TestDateTile({required this.testDate, required this.onTap});

  @override
  Widget build(BuildContext context) {
    return ListTile(
      dense: true,
      leading: const Icon(Icons.event_outlined),
      title: Text(context.l10n.evaluationFormTestDate),
      subtitle: Text(context.shortDate(testDate)),
      onTap: onTap,
    );
  }
}

final class _EvaluationOptionRadios extends StatelessWidget {
  final EvaluationOption? selected;
  final ValueChanged<EvaluationOption?> onChanged;

  const _EvaluationOptionRadios({
    required this.selected,
    required this.onChanged,
  });

  @override
  Widget build(BuildContext context) {
    return RadioGroup<EvaluationOption>(
      groupValue: selected,
      onChanged: onChanged,
      child: Column(
        children: [
          for (final option in EvaluationOption.values)
            RadioListTile<EvaluationOption>(
              dense: true,
              value: option,
              title: Text(context.l10n.evaluationOptionName(option)),
            ),
        ],
      ),
    );
  }
}

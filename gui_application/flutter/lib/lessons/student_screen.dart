import 'dart:async';

import 'package:bloc_signals_flutter/bloc_signals_flutter.dart';
import 'package:flutter/material.dart';
import 'package:flutter_application/errors/error_message.dart';
import 'package:flutter_application/errors/error_report.dart';
import 'package:flutter_application/evaluation_form/evaluation_form_choices.dart';
import 'package:flutter_application/evaluation_form/evaluation_form_presenter.dart';
import 'package:flutter_application/evaluation_form/widgets/evaluation_form_button.dart';
import 'package:flutter_application/evaluation_form/widgets/evaluation_form_options_dialog.dart';
import 'package:flutter_application/l10n/l10n.dart';
import 'package:flutter_application/lessons/lessons_presenter.dart';
import 'package:flutter_application/lessons/widgets/back_bar.dart';
import 'package:flutter_application/lessons/widgets/category_lessons_view.dart';
import 'package:flutter_application/lessons/widgets/checkpoint_timeline.dart';
import 'package:flutter_application/lessons/widgets/unknown_level_banner.dart';
import 'package:flutter_application/lessons/lessons_view_models.dart';
import 'package:flutter_application/widgets/error_panel.dart';
import 'package:flutter_application/widgets/loading_indicator.dart';

class StudentScreen extends StatefulWidget {
  final String studentId;
  final String? studentName;

  const StudentScreen({super.key, required this.studentId, this.studentName});

  @override
  State<StudentScreen> createState() => _StudentScreenState();
}

final class _StudentScreenState extends State<StudentScreen> {
  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (!mounted) return;
      context.read<LessonsPresenter>().load(widget.studentId);
      context.read<EvaluationFormPresenter>().reset();
    });
  }

  @override
  Widget build(BuildContext context) {
    return BlocSignalListener<EvaluationFormPresenter, EvaluationFormState>(
      listener: (context, state) =>
          _announceEvaluationForm(context, state, studentId: widget.studentId),
      child: Scaffold(
        body: Column(
          children: [
            BackBar(
              studentName: widget.studentName,
              trailing: EvaluationFormButton(studentId: widget.studentId),
            ),
            const Divider(height: 1),
            Expanded(
              child: BlocSignalBuilder<LessonsPresenter, LessonsState>(
                builder: (context, state) => switch (state) {
                  LessonsLoading() => const LoadingIndicator(),
                  LessonsLoaded(:final view, :final progress) => _StudentDetail(
                    view: view,
                    progress: progress,
                  ),
                  LessonsFailure(:final report) => ErrorPanel(
                    report: report,
                    onRetry: () =>
                        context.read<LessonsPresenter>().load(widget.studentId),
                  ),
                  _ => const SizedBox.shrink(),
                },
              ),
            ),
          ],
        ),
      ),
    );
  }
}

void _announceEvaluationForm(
  BuildContext context,
  EvaluationFormState state, {
  required String studentId,
}) {
  switch (state) {
    case EvaluationFormChoosing(
      :final testDate,
      :final option,
      :final methodName,
    ):
      unawaited(
        _chooseEvaluationFormOptions(
          context,
          testDate,
          option,
          methodName,
          studentId: studentId,
        ),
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
  DateTime testDate,
  EvaluationOption? option,
  String methodName, {
  required String studentId,
}) async {
  final EvaluationFormPresenter presenter = context
      .read<EvaluationFormPresenter>();

  await presenter.proceed(
    studentId,
    await showDialog<EvaluationFormChoices>(
      context: context,
      builder: (_) => EvaluationFormOptionsDialog(
        testDate: testDate,
        option: option,
        methodName: methodName,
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

final class _StudentDetail extends StatelessWidget {
  final StudentLessonsView view;
  final ProgressStatus progress;

  const _StudentDetail({required this.view, required this.progress});

  @override
  Widget build(BuildContext context) {
    return Column(
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 12, 16, 0),
          child: _ProgressSection(progress: progress),
        ),
        const SizedBox(height: 12),
        Expanded(child: _LessonsTabs(view: view)),
      ],
    );
  }
}

final class _ProgressSection extends StatelessWidget {
  final ProgressStatus progress;

  const _ProgressSection({required this.progress});

  @override
  Widget build(BuildContext context) {
    return switch (progress) {
      ProgressAvailable(:final view) => CheckpointTimeline(progress: view),
      ProgressNoInstrumentAssigned() => _ProgressNotice(
        icon: Icons.music_off_outlined,
        message: context.l10n.progressNoInstrument,
      ),
      ProgressUnknownLevel(:final raw) => UnknownLevelBanner(raw: raw),
      ProgressNotAMusician() => _ProgressNotice(
        icon: Icons.info_outline,
        message: context.l10n.progressNotAMusician,
      ),
      ProgressUnavailable(:final report) => _ProgressNotice(
        icon: Icons.info_outline,
        message: context.l10n.progressUnavailable(
          context.l10n.errorMessage(report.reason),
        ),
        details: report.details,
      ),
    };
  }
}

final class _ProgressNotice extends StatelessWidget {
  final IconData icon;
  final String message;
  final String details;

  const _ProgressNotice({
    required this.icon,
    required this.message,
    this.details = '',
  });

  @override
  Widget build(BuildContext context) {
    return Card(
      margin: EdgeInsets.zero,
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                Icon(
                  icon,
                  color: Theme.of(context).colorScheme.onSurfaceVariant,
                ),
                const SizedBox(width: 12),
                Expanded(child: Text(message)),
              ],
            ),
            if (details.isNotEmpty) TechnicalDetails(details: details),
          ],
        ),
      ),
    );
  }
}

final class _LessonsTabs extends StatelessWidget {
  final StudentLessonsView view;

  const _LessonsTabs({required this.view});

  @override
  Widget build(BuildContext context) {
    return DefaultTabController(
      length: 2,
      child: Column(
        children: [
          TabBar(
            tabs: [
              Tab(text: context.l10n.lessonsMsaTab(view.msa.length)),
              Tab(text: context.l10n.lessonsMethodTab(view.method.length)),
            ],
          ),
          Expanded(
            child: TabBarView(
              children: [
                CategoryLessonsView(
                  lessons: view.msa,
                  emptyMessage: context.l10n.lessonsNoMsa,
                ),
                CategoryLessonsView(
                  lessons: view.method,
                  emptyMessage: context.l10n.lessonsNoMethod,
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

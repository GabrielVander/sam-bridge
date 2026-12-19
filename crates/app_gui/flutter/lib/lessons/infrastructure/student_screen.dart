import 'package:bloc_signals_flutter/bloc_signals_flutter.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';
import 'package:sam_bridge/design_system/infrastructure/error_panel.dart';
import 'package:sam_bridge/design_system/infrastructure/loading_indicator.dart';
import 'package:sam_bridge/errors/infrastructure/error_message.dart';
import 'package:sam_bridge/l10n/l10n.dart';
import 'package:sam_bridge/lessons/infrastructure/back_bar.dart';
import 'package:sam_bridge/lessons/infrastructure/category_lessons_view.dart';
import 'package:sam_bridge/lessons/infrastructure/checkpoint_timeline.dart';
import 'package:sam_bridge/lessons/infrastructure/lessons_presenter.dart';
import 'package:sam_bridge/lessons/infrastructure/unknown_level_banner.dart';
import 'package:sam_bridge/routing/infrastructure/routes.dart';
import 'package:sam_bridge/rust/lessons/adapters/lessons_state.dart';
import 'package:sam_bridge/rust/lessons/adapters/progress.dart';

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
      context.read<LessonsPresenter>().rust.load(studentId: widget.studentId);
    });
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      body: Column(
        children: [
          BackBar(
            studentName: widget.studentName,
            trailing: FilledButton.tonalIcon(
              icon: const Icon(Icons.assignment_outlined),
              label: Text(context.l10n.testRequestTitle),
              onPressed: () => context.go(Routes.testRequest(widget.studentId)),
            ),
          ),
          const Divider(height: 1),
          Expanded(
            child: BlocSignalBuilder<LessonsPresenter, LessonsState>(
              builder: (context, state) => switch (state) {
                LessonsState_Loading() => const LoadingIndicator(),
                LessonsState_Loaded() => _StudentDetail(state),
                LessonsState_Failure(:final report) => ErrorPanel(
                  report: report,
                  onRetry: () => context.read<LessonsPresenter>().rust.load(
                    studentId: widget.studentId,
                  ),
                ),
                LessonsState_Idle() => const SizedBox.shrink(),
              },
            ),
          ),
        ],
      ),
    );
  }
}

final class _StudentDetail extends StatelessWidget {
  final LessonsState_Loaded state;

  const _StudentDetail(this.state);

  @override
  Widget build(BuildContext context) {
    return Column(
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 12, 16, 0),
          child: _ProgressSection(progress: state.progress),
        ),
        const SizedBox(height: 12),
        Expanded(
          child: _LessonsTabs(msa: state.msa, method: state.method),
        ),
      ],
    );
  }
}

final class _ProgressSection extends StatelessWidget {
  final ProgressDto progress;

  const _ProgressSection({required this.progress});

  @override
  Widget build(BuildContext context) {
    return switch (progress) {
      ProgressDto_Assessed(:final assessment) => CheckpointTimeline(
        progress: assessment,
      ),
      ProgressDto_NoInstrumentAssigned() => _ProgressNotice(
        icon: Icons.music_off_outlined,
        message: context.l10n.progressNoInstrument,
      ),
      ProgressDto_UnknownLevel(:final rawLevel) => UnknownLevelBanner(
        raw: rawLevel,
      ),
      ProgressDto_NotAMusician() => _ProgressNotice(
        icon: Icons.info_outline,
        message: context.l10n.progressNotAMusician,
      ),
      ProgressDto_Unavailable(:final report) => _ProgressNotice(
        icon: Icons.info_outline,
        message: context.l10n.progressUnavailable(
          context.l10n.errorMessage(report.kind),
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
  final List<LessonItemDto> msa;
  final List<LessonItemDto> method;

  const _LessonsTabs({required this.msa, required this.method});

  @override
  Widget build(BuildContext context) {
    return DefaultTabController(
      length: 2,
      child: Column(
        children: [
          TabBar(
            tabs: [
              Tab(text: context.l10n.lessonsMsaTab(msa.length)),
              Tab(text: context.l10n.lessonsMethodTab(method.length)),
            ],
          ),
          Expanded(
            child: TabBarView(
              children: [
                CategoryLessonsView(
                  lessons: msa,
                  emptyMessage: context.l10n.lessonsNoMsa,
                ),
                CategoryLessonsView(
                  lessons: method,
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

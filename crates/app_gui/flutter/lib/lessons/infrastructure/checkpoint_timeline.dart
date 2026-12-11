import 'package:material_ui/material_ui.dart';
import 'package:sam_bridge/design_system/infrastructure/progress_bar.dart';
import 'package:sam_bridge/l10n/l10n.dart';
import 'package:sam_bridge/lessons/use_cases/ports/assess_student_progress_use_case.dart';
import 'package:sam_bridge/musician_level/use_cases/ports/level.dart';
import 'package:sam_bridge/musician_level/infrastructure/level_name.dart';

final class CheckpointTimeline extends StatelessWidget {
  final ProgressAssessment progress;

  const CheckpointTimeline({super.key, required this.progress});

  @override
  Widget build(BuildContext context) {
    return Card(
      margin: EdgeInsets.zero,
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              context.l10n.progressTitle,
              style: Theme.of(context).textTheme.titleMedium,
            ),
            const SizedBox(height: 16),
            _Timeline(checkpoints: progress.checkpoints),
            const SizedBox(height: 20),
            if (progress.nextLevel case final nextLevel?)
              _NextExamProgress(nextLevel: nextLevel, progress: progress)
            else
              _AllLevelsReached(message: context.l10n.progressAllLevelsReached),
          ],
        ),
      ),
    );
  }
}

final class _NextExamProgress extends StatelessWidget {
  final Level nextLevel;
  final ProgressAssessment progress;

  const _NextExamProgress({required this.nextLevel, required this.progress});

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      mainAxisSize: MainAxisSize.min,
      children: [
        Text(
          context.l10n.progressTowards(context.l10n.levelName(nextLevel)),
          style: Theme.of(context).textTheme.labelLarge,
        ),
        const SizedBox(height: 10),
        ProgressBar(
          label: context.l10n.msa,
          percent: progress.msaRelativePercent,
        ),
        const SizedBox(height: 6),
        ProgressBar(
          label: context.l10n.method,
          percent: progress.methodRelativePercent,
        ),
      ],
    );
  }
}

final class _AllLevelsReached extends StatelessWidget {
  final String message;

  const _AllLevelsReached({required this.message});

  @override
  Widget build(BuildContext context) {
    return Row(
      children: [
        Icon(Icons.emoji_events, color: Colors.amber.shade700, size: 20),
        const SizedBox(width: 8),
        Text(message, style: Theme.of(context).textTheme.labelLarge),
      ],
    );
  }
}

final class _Timeline extends StatelessWidget {
  final List<Checkpoint> checkpoints;

  const _Timeline({required this.checkpoints});

  @override
  Widget build(BuildContext context) {
    return Row(
      crossAxisAlignment: CrossAxisAlignment.center,
      children: [
        for (var i = 0; i < checkpoints.length; i++) ...[
          if (i > 0)
            Expanded(
              child: Padding(
                padding: const EdgeInsets.only(bottom: 22),
                child: _Connector(
                  filled: checkpoints[i].status == CheckpointStatus.achieved,
                ),
              ),
            ),
          _CheckpointDot(checkpoint: checkpoints[i]),
        ],
      ],
    );
  }
}

final class _Connector extends StatelessWidget {
  final bool filled;

  const _Connector({required this.filled});

  @override
  Widget build(BuildContext context) {
    return Container(
      height: 2,
      color: filled
          ? Theme.of(context).colorScheme.primary
          : Theme.of(context).colorScheme.surfaceContainerHighest,
    );
  }
}

final class _CheckpointDot extends StatelessWidget {
  final Checkpoint checkpoint;

  const _CheckpointDot({required this.checkpoint});

  @override
  Widget build(BuildContext context) {
    final colorScheme = Theme.of(context).colorScheme;
    final label = context.l10n.levelName(checkpoint.level);
    final (icon, color, tooltip) = switch (checkpoint.status) {
      CheckpointStatus.achieved => (
        Icons.check_circle,
        colorScheme.primary,
        label,
      ),
      CheckpointStatus.readyForExam => (
        Icons.star,
        Colors.amber.shade700,
        context.l10n.checkpointReady(label),
      ),
      CheckpointStatus.pending => (
        Icons.radio_button_unchecked,
        colorScheme.outline,
        label,
      ),
    };

    return Tooltip(
      message: tooltip,
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          Icon(icon, color: color, size: 26),
          const SizedBox(height: 4),
          SizedBox(
            width: 68,
            child: Text(
              label,
              textAlign: TextAlign.center,
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: Theme.of(context).textTheme.labelSmall,
            ),
          ),
        ],
      ),
    );
  }
}

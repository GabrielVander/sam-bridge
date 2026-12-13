import 'package:material_ui/material_ui.dart';
import 'package:sam_bridge/design_system/infrastructure/info_chip.dart';
import 'package:sam_bridge/l10n/l10n.dart';
import 'package:sam_bridge/lessons/infrastructure/clef_name.dart';
import 'package:sam_bridge/rust/lessons/adapters/lessons_state.dart';

final class LessonCard extends StatelessWidget {
  final LessonItemDto lesson;

  const LessonCard(this.lesson, {super.key});

  @override
  Widget build(BuildContext context) {
    return Card(
      margin: EdgeInsets.zero,
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            _LessonKindAvatar(kind: lesson.kind),
            const SizedBox(width: 14),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  _LessonHeadline(lesson: lesson),
                  if (lesson.method.isNotEmpty) ...[
                    const SizedBox(height: 6),
                    Text(
                      lesson.method,
                      style: Theme.of(context).textTheme.labelMedium,
                    ),
                  ],
                  if (lesson.hasNotes) ...[
                    const SizedBox(height: 8),
                    _LessonNotes(lesson: lesson),
                  ],
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}

final class _LessonKindAvatar extends StatelessWidget {
  final LessonKindDto kind;

  const _LessonKindAvatar({required this.kind});

  @override
  Widget build(BuildContext context) {
    final ColorScheme colors = Theme.of(context).colorScheme;

    return CircleAvatar(
      radius: 18,
      backgroundColor: colors.secondaryContainer,
      child: Icon(
        kind == LessonKindDto.msa ? Icons.menu_book : Icons.music_note,
        size: 18,
        color: colors.onSecondaryContainer,
      ),
    );
  }
}

final class _LessonHeadline extends StatelessWidget {
  final LessonItemDto lesson;

  const _LessonHeadline({required this.lesson});

  @override
  Widget build(BuildContext context) {
    final DateDto? date = lesson.date;

    return Wrap(
      spacing: 6,
      runSpacing: 6,
      crossAxisAlignment: WrapCrossAlignment.center,
      children: [
        Text(
          date == null
              ? '—'
              : context.shortDate(DateTime(date.year, date.month, date.day)),
          style: Theme.of(context).textTheme.titleMedium,
        ),
        if (lesson.phase.isNotEmpty)
          InfoChip(label: context.l10n.lessonPhase(lesson.phase)),
        if (lesson.page.isNotEmpty)
          InfoChip(label: context.l10n.lessonPage(lesson.page)),
        if (lesson.lesson.isNotEmpty)
          InfoChip(label: context.l10n.lessonNumber(lesson.lesson)),
      ],
    );
  }
}

final class _LessonNotes extends StatelessWidget {
  final LessonItemDto lesson;

  const _LessonNotes({required this.lesson});

  @override
  Widget build(BuildContext context) {
    final ClefDto? clef = lesson.clef;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        if (clef != null)
          Text(context.l10n.lessonClef(context.l10n.clefName(clef))),
        if (lesson.description.isNotEmpty) ...[
          const SizedBox(height: 2),
          Text(lesson.description),
        ],
        if (lesson.instructor.isNotEmpty) ...[
          const SizedBox(height: 4),
          Text(lesson.instructor, style: Theme.of(context).textTheme.bodySmall),
        ],
      ],
    );
  }
}

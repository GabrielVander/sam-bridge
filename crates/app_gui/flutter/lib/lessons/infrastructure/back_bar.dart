import 'package:material_ui/material_ui.dart';
import 'package:go_router/go_router.dart';
import 'package:sam_bridge/routing/infrastructure/routes.dart';
import 'package:sam_bridge/l10n/l10n.dart';

final class BackBar extends StatelessWidget {
  final String? studentName;
  final Widget? trailing;

  const BackBar({super.key, this.studentName, this.trailing});

  @override
  Widget build(BuildContext context) {
    final name = studentName;
    return Padding(
      padding: const EdgeInsets.fromLTRB(8, 8, 8, 4),
      child: Row(
        children: [
          IconButton(
            tooltip: context.l10n.back,
            icon: const Icon(Icons.arrow_back),
            onPressed: () => context.go(Routes.students),
          ),
          const SizedBox(width: 4),
          Text(
            context.l10n.studentList,
            style: Theme.of(context).textTheme.titleMedium,
          ),
          if (name != null && name.isNotEmpty)
            _StudentNameCrumb(name: name)
          else
            const Spacer(),
          ?trailing,
        ],
      ),
    );
  }
}

final class _StudentNameCrumb extends StatelessWidget {
  final String name;

  const _StudentNameCrumb({required this.name});

  @override
  Widget build(BuildContext context) {
    return Expanded(
      child: Row(
        children: [
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: 6),
            child: Icon(
              Icons.chevron_right,
              size: 18,
              color: Theme.of(context).colorScheme.onSurfaceVariant,
            ),
          ),
          Expanded(
            child: Text(
              name,
              style: Theme.of(context).textTheme.titleMedium
                  ?.copyWith(fontWeight: FontWeight.bold),
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
            ),
          ),
        ],
      ),
    );
  }
}

import 'package:material_ui/material_ui.dart';
import 'package:go_router/go_router.dart';
import 'package:sam_bridge/l10n/l10n.dart';
import 'package:sam_bridge/routing/infrastructure/routes.dart';
import 'package:sam_bridge/window/adapters/window_controls.dart';
import 'package:sam_bridge/window/infrastructure/window_title_bar.dart';

class MainScreen extends StatelessWidget {
  final WindowControls? windowControls;
  final bool offersSettings;
  final Widget child;

  const MainScreen({
    super.key,
    required this.windowControls,
    required this.offersSettings,
    required this.child,
  });

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: WindowTitleBar(
        title: context.l10n.appTitle,
        controls: windowControls,
        actions: [
          if (offersSettings)
            IconButton(
              icon: const Icon(Icons.settings),
              tooltip: context.l10n.settings,
              onPressed: () => context.push(Routes.settings),
            ),
        ],
      ),
      body: child,
    );
  }
}

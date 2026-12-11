import 'package:bloc_signals_flutter/bloc_signals_flutter.dart';
import 'package:material_ui/material_ui.dart';
import 'package:sam_bridge/design_system/adapters/loading_presenter.dart';
import 'package:sam_bridge/l10n/l10n.dart';

class LoadingIndicator extends StatefulWidget {
  const LoadingIndicator({super.key});

  @override
  State<LoadingIndicator> createState() => _LoadingIndicatorState();
}

class _LoadingIndicatorState extends State<LoadingIndicator> {
  final LoadingPresenter _presenter = LoadingPresenter();

  @override
  void dispose() {
    _presenter.close();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Center(
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 24),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            const CircularProgressIndicator(),
            BlocSignalBuilder<LoadingPresenter, LoadingState>(
              bloc: _presenter,
              builder: (context, state) => switch (state) {
                Waiting() => const SizedBox.shrink(),
                WaitingLong() => Padding(
                  padding: const EdgeInsets.only(top: 16),
                  child: Text(
                    context.l10n.slowConnection,
                    textAlign: TextAlign.center,
                  ),
                ),
              },
            ),
          ],
        ),
      ),
    );
  }
}

import 'package:bloc_signals_flutter/bloc_signals_flutter.dart';
import 'package:material_ui/material_ui.dart';
import 'package:sam_bridge/design_system/infrastructure/error_panel.dart';
import 'package:sam_bridge/design_system/infrastructure/loading_indicator.dart';
import 'package:sam_bridge/rust/test_request/adapters/test_request_state.dart';
import 'package:sam_bridge/test_request/infrastructure/test_request_presenter.dart';
import 'package:sam_bridge/test_request/use_cases/ports/document_outlet.dart';

class TestRequestScreen extends StatefulWidget {
  final String studentId;
  final DocumentOutlet outlet;

  const TestRequestScreen({
    super.key,
    required this.studentId,
    required this.outlet,
  });

  @override
  State<TestRequestScreen> createState() => _TestRequestScreenState();
}

final class _TestRequestScreenState extends State<TestRequestScreen> {
  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (!mounted) return;
      _draft();
    });
  }

  void _draft() => context.read<TestRequestPresenter>().rust.draft(
    studentId: widget.studentId,
  );

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      body: BlocSignalBuilder<TestRequestPresenter, TestRequestState>(
        builder: (context, state) => switch (state) {
          TestRequestState_Drafting() => const LoadingIndicator(),
          TestRequestState_Editing() => const SizedBox.shrink(),
          TestRequestState_Failure(:final report) => ErrorPanel(
            report: report,
            onRetry: _draft,
          ),
          TestRequestState_Idle() => const SizedBox.shrink(),
        },
      ),
    );
  }
}

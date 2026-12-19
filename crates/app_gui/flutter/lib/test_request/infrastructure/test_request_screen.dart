import 'dart:typed_data';

import 'package:bloc_signals_flutter/bloc_signals_flutter.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';
import 'package:sam_bridge/design_system/infrastructure/error_panel.dart';
import 'package:sam_bridge/design_system/infrastructure/loading_indicator.dart';
import 'package:sam_bridge/l10n/l10n.dart';
import 'package:sam_bridge/routing/infrastructure/routes.dart';
import 'package:sam_bridge/rust/lessons/adapters/lessons_state.dart';
import 'package:sam_bridge/rust/test_request/adapters/test_request_state.dart';
import 'package:sam_bridge/test_request/infrastructure/test_request_presenter.dart';
import 'package:sam_bridge/test_request/adapters/gateways/document_outlet.dart';

const double _a4WidthOverHeight = 210 / 297;

class TestRequestScreen extends StatefulWidget {
  final String studentId;
  final DocumentOutletGateway outlet;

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
      body: Column(
        children: [
          _BackToStudent(studentId: widget.studentId),
          const Divider(height: 1),
          Expanded(child: _content()),
        ],
      ),
    );
  }

  Widget _content() {
    return BlocSignalBuilder<TestRequestPresenter, TestRequestState>(
      builder: (context, state) => switch (state) {
        TestRequestState_Drafting() => const LoadingIndicator(),
        TestRequestState_Editing() => _TestRequestEditor(
          key: ValueKey(widget.studentId),
          state: state,
          outlet: widget.outlet,
        ),
        TestRequestState_Failure(:final report) => ErrorPanel(
          report: report,
          onRetry: _draft,
        ),
        TestRequestState_Idle() => const SizedBox.shrink(),
      },
    );
  }
}

final class _BackToStudent extends StatelessWidget {
  final String studentId;

  const _BackToStudent({required this.studentId});

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.fromLTRB(8, 8, 8, 4),
      child: Row(
        children: [
          IconButton(
            tooltip: context.l10n.back,
            icon: const Icon(Icons.arrow_back),
            onPressed: () => context.go(Routes.student(studentId)),
          ),
          const SizedBox(width: 4),
          Text(
            context.l10n.testRequestTitle,
            style: Theme.of(context).textTheme.titleMedium,
          ),
        ],
      ),
    );
  }
}

final class _TestRequestEditor extends StatelessWidget {
  final TestRequestState_Editing state;
  final DocumentOutletGateway outlet;

  const _TestRequestEditor({
    super.key,
    required this.state,
    required this.outlet,
  });

  @override
  Widget build(BuildContext context) {
    return Column(
      children: [
        _EditorHeader(state: state, outlet: outlet),
        const Divider(height: 1),
        Expanded(child: _FormBesidePreview(state: state)),
      ],
    );
  }
}

final class _EditorHeader extends StatelessWidget {
  final TestRequestState_Editing state;
  final DocumentOutletGateway outlet;

  const _EditorHeader({required this.state, required this.outlet});

  @override
  Widget build(BuildContext context) {
    final l10n = context.l10n;

    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 8, 16, 8),
      child: Row(
        spacing: 8,
        children: [
          const Spacer(),
          FilledButton.tonalIcon(
            icon: const Icon(Icons.print_outlined),
            label: Text(l10n.testRequestPrint),
            onPressed: () => outlet.print(state.pdf, fileName: state.fileName),
          ),
          FilledButton.icon(
            icon: const Icon(Icons.share_outlined),
            label: Text(l10n.testRequestShare),
            onPressed: () => outlet.share(state.pdf, fileName: state.fileName),
          ),
        ],
      ),
    );
  }
}

final class _FormBesidePreview extends StatelessWidget {
  final TestRequestState_Editing state;

  const _FormBesidePreview({required this.state});

  @override
  Widget build(BuildContext context) {
    final form = _TestRequestForm(drafted: state.request);
    final preview = _FormPreview(preview: state.preview);

    return LayoutBuilder(
      builder: (context, constraints) => constraints.maxWidth >= 840
          ? Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Expanded(child: SingleChildScrollView(child: form)),
                Expanded(child: SingleChildScrollView(child: preview)),
              ],
            )
          : ListView(children: [form, preview]),
    );
  }
}

final class _TestRequestForm extends StatefulWidget {
  final TestRequestDto drafted;

  const _TestRequestForm({required this.drafted});

  @override
  State<_TestRequestForm> createState() => _TestRequestFormState();
}

/// Keeps the request being edited, so that a change sent before Rust answers
/// the previous one still carries every earlier change.
final class _TestRequestFormState extends State<_TestRequestForm> {
  late TestRequestDto _request = widget.drafted;

  void _revise(TestRequestDto request) {
    setState(() => _request = request);
    context.read<TestRequestPresenter>().rust.revise(request: request);
  }

  Future<void> _pickDate(DateDto shown) async {
    final DateTime day = _dayOf(shown);
    final DateTime? picked = await showDatePicker(
      context: context,
      initialDate: day,
      firstDate: DateTime(day.year - 1),
      lastDate: DateTime(day.year + 1, 12, 31),
    );

    if (picked == null || !mounted) return;
    _revise(
      _request.copyWith(
        date: DateDto(year: picked.year, month: picked.month, day: picked.day),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final l10n = context.l10n;
    final DateDto date = _request.date;

    return Padding(
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: 12,
        children: [
          _Field(
            label: l10n.testRequestLocality,
            text: _request.locality,
            onChanged: (text) => _revise(_request.copyWith(locality: text)),
          ),
          InkWell(
            onTap: () => _pickDate(date),
            child: InputDecorator(
              decoration: InputDecoration(labelText: l10n.testRequestDate),
              child: Text(context.shortDate(_dayOf(date))),
            ),
          ),
          _Field(
            label: l10n.testRequestStudent,
            text: _request.student,
            onChanged: (text) => _revise(_request.copyWith(student: text)),
          ),
          _Field(
            label: l10n.testRequestCongregation,
            text: _request.congregation,
            onChanged: (text) => _revise(_request.copyWith(congregation: text)),
          ),
          _Field(
            label: l10n.testRequestInstrument,
            text: _request.instrument,
            onChanged: (text) => _revise(_request.copyWith(instrument: text)),
          ),
          _Field(
            label: l10n.testRequestMethod,
            text: _request.method,
            onChanged: (text) => _revise(_request.copyWith(method: text)),
          ),
          _KindChoice(
            chosen: _request.kind,
            onChosen: (kind) => _revise(_request.withKind(kind)),
          ),
          if (_request.kind == RequestKindDto.instrumentChange) ...[
            _Field(
              label: l10n.testRequestChangedFrom,
              text: _request.changedFrom,
              onChanged: (text) =>
                  _revise(_request.copyWith(changedFrom: text)),
            ),
            _Field(
              label: l10n.testRequestChangedTo,
              text: _request.changedTo,
              onChanged: (text) => _revise(_request.copyWith(changedTo: text)),
            ),
          ],
        ],
      ),
    );
  }
}

final class _KindChoice extends StatelessWidget {
  final RequestKindDto? chosen;
  final ValueChanged<RequestKindDto?> onChosen;

  const _KindChoice({required this.chosen, required this.onChosen});

  @override
  Widget build(BuildContext context) {
    return InputDecorator(
      decoration: InputDecoration(labelText: context.l10n.testRequestKind),
      child: Wrap(
        spacing: 8,
        runSpacing: 8,
        children: [
          for (final kind in RequestKindDto.values)
            ChoiceChip(
              label: Text(_nameOf(context, kind)),
              selected: kind == chosen,
              onSelected: (selected) => onChosen(selected ? kind : null),
            ),
        ],
      ),
    );
  }
}

String _nameOf(BuildContext context, RequestKindDto kind) => switch (kind) {
  RequestKindDto.youthMeeting => context.l10n.testRequestYouthMeeting,
  RequestKindDto.officialService => context.l10n.testRequestOfficialService,
  RequestKindDto.instrumentChange => context.l10n.testRequestInstrumentChange,
};

final class _Field extends StatefulWidget {
  final String label;
  final String text;
  final ValueChanged<String> onChanged;

  const _Field({
    required this.label,
    required this.text,
    required this.onChanged,
  });

  @override
  State<_Field> createState() => _FieldState();
}

final class _FieldState extends State<_Field> {
  late final TextEditingController _controller = TextEditingController(
    text: widget.text,
  );

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => TextField(
    controller: _controller,
    decoration: InputDecoration(labelText: widget.label),
    onChanged: widget.onChanged,
  );
}

final class _FormPreview extends StatelessWidget {
  final Uint8List preview;

  const _FormPreview({required this.preview});

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.all(16),
    child: Semantics(
      container: true,
      image: true,
      label: context.l10n.testRequestPreview,
      child: AspectRatio(
        aspectRatio: _a4WidthOverHeight,
        child: Image.memory(
          preview,
          gaplessPlayback: true,
          fit: BoxFit.contain,
          excludeFromSemantics: true,
        ),
      ),
    ),
  );
}

DateTime _dayOf(DateDto date) => DateTime(date.year, date.month, date.day);

extension on TestRequestDto {
  TestRequestDto copyWith({
    DateDto? date,
    String? locality,
    String? student,
    String? congregation,
    String? instrument,
    String? method,
    String? changedFrom,
    String? changedTo,
  }) => TestRequestDto(
    date: date ?? this.date,
    locality: locality ?? this.locality,
    student: student ?? this.student,
    congregation: congregation ?? this.congregation,
    instrument: instrument ?? this.instrument,
    method: method ?? this.method,
    kind: kind,
    changedFrom: changedFrom ?? this.changedFrom,
    changedTo: changedTo ?? this.changedTo,
  );

  TestRequestDto withKind(RequestKindDto? kind) => TestRequestDto(
    date: date,
    locality: locality,
    student: student,
    congregation: congregation,
    instrument: instrument,
    method: method,
    kind: kind,
    changedFrom: changedFrom,
    changedTo: changedTo,
  );
}

import 'package:bloc_signals_flutter/bloc_signals_flutter.dart';
import 'package:material_ui/material_ui.dart';
import 'package:sam_bridge/design_system/infrastructure/error_panel.dart';
import 'package:sam_bridge/design_system/infrastructure/loading_indicator.dart';
import 'package:sam_bridge/l10n/l10n.dart';
import 'package:sam_bridge/roster/infrastructure/location_picker_dialog.dart';
import 'package:sam_bridge/roster/infrastructure/roster_presenter.dart';
import 'package:sam_bridge/roster/infrastructure/student_card.dart';
import 'package:sam_bridge/rust/roster/adapters/roster_state.dart';
import 'package:sam_bridge/rust/roster/infrastructure/roster_bridge.dart';

class StudentsScreen extends StatefulWidget {
  const StudentsScreen({super.key});

  @override
  State<StudentsScreen> createState() => _StudentsScreenState();
}

final class _StudentsScreenState extends State<StudentsScreen> {
  late final TextEditingController _searchController;

  @override
  void initState() {
    super.initState();
    _searchController = TextEditingController(text: _rust.searchedName());
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (mounted) _rust.open();
    });
  }

  @override
  void dispose() {
    _searchController.dispose();
    super.dispose();
  }

  RosterBridge get _rust => context.read<RosterPresenter>().rust;

  @override
  Widget build(BuildContext context) {
    return BlocSignalBuilder<RosterPresenter, RosterState>(
      builder: (context, state) => switch (state) {
        RosterState_Loading() => const LoadingIndicator(),
        RosterState_Loaded() => _loaded(state),
        RosterState_Failure(:final report) => ErrorPanel(
          report: report,
          onRetry: () => _rust.load(),
        ),
        RosterState_Idle() => const SizedBox.shrink(),
      },
    );
  }

  Widget _loaded(RosterState_Loaded state) => Column(
    children: [
      _SearchField(
        controller: _searchController,
        canClear: state.canClearSearch,
        onChanged: (name) => _rust.search(name: name),
        onCleared: _clearSearch,
      ),
      _LocationFilterBar(
        filter: state.locationFilter,
        isFiltering: state.isFiltering,
        onPickLocations: () => _pickLocations(state),
        onClearFilters: _clearFilters,
      ),
      if (state.locationFilter case LocationFilterDto_Chosen(:final locations))
        _ChosenLocationChips(
          locations: locations,
          onRemoved: (location) => _rust.removeLocation(location: location),
        ),
      const SizedBox(height: 12),
      const Divider(height: 1),
      Expanded(
        child: switch (state.listing) {
          RosterListingDto_NoStudents() => Center(
            child: Text(context.l10n.rosterNoStudents),
          ),
          RosterListingDto_NoMatches(
            :final searchedName,
            :final chosenLocations,
          ) =>
            _NoResults(
              searchedName: searchedName,
              chosenLocations: chosenLocations,
              onClearFilters: _clearFilters,
            ),
          RosterListingDto_Matches(:final students) => _StudentsList(students),
        },
      ),
    ],
  );

  void _clearSearch() {
    _searchController.clear();
    _rust.clearSearch();
  }

  void _clearFilters() {
    _searchController.clear();
    _rust.clearFilters();
  }

  Future<void> _pickLocations(RosterState_Loaded state) async {
    final Set<String>? chosen = await showDialog(
      context: context,
      builder: (_) => LocationPickerDialog(
        available: state.availableLocations,
        selected: switch (state.locationFilter) {
          LocationFilterDto_Any() => const {},
          LocationFilterDto_Chosen(:final locations) => locations.toSet(),
        },
      ),
    );
    if (chosen != null && mounted) {
      _rust.chooseLocations(locations: chosen.toList());
    }
  }
}

final class _SearchField extends StatelessWidget {
  final TextEditingController controller;
  final bool canClear;
  final ValueChanged<String> onChanged;
  final VoidCallback onCleared;

  const _SearchField({
    required this.controller,
    required this.canClear,
    required this.onChanged,
    required this.onCleared,
  });

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 16, 16, 12),
      child: TextField(
        controller: controller,
        decoration: InputDecoration(
          prefixIcon: const Icon(Icons.search),
          hintText: context.l10n.rosterSearchHint,
          suffixIcon: canClear
              ? IconButton(
                  tooltip: context.l10n.rosterClearSearch,
                  icon: const Icon(Icons.clear),
                  onPressed: onCleared,
                )
              : null,
        ),
        textInputAction: TextInputAction.search,
        onChanged: onChanged,
      ),
    );
  }
}

final class _LocationFilterBar extends StatelessWidget {
  final LocationFilterDto filter;
  final bool isFiltering;
  final VoidCallback onPickLocations;
  final VoidCallback onClearFilters;

  const _LocationFilterBar({
    required this.filter,
    required this.isFiltering,
    required this.onPickLocations,
    required this.onClearFilters,
  });

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 16),
      child: Row(
        children: [
          Expanded(
            child: OutlinedButton.icon(
              icon: const Icon(Icons.filter_list, size: 18),
              label: Text(switch (filter) {
                LocationFilterDto_Any() => context.l10n.rosterFilterByLocation,
                LocationFilterDto_Chosen(:final locations) =>
                  context.l10n.rosterSelectedLocations(locations.length),
              }),
              onPressed: onPickLocations,
            ),
          ),
          if (isFiltering) ...[
            const SizedBox(width: 8),
            TextButton(
              onPressed: onClearFilters,
              child: Text(context.l10n.clear),
            ),
          ],
        ],
      ),
    );
  }
}

final class _ChosenLocationChips extends StatelessWidget {
  final List<String> locations;
  final ValueChanged<String> onRemoved;

  const _ChosenLocationChips({
    required this.locations,
    required this.onRemoved,
  });

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 12, 16, 0),
      child: Wrap(
        spacing: 8,
        runSpacing: 8,
        children: [
          for (final location in locations)
            InputChip(
              label: Text(location),
              onDeleted: () => onRemoved(location),
            ),
        ],
      ),
    );
  }
}

final class _NoResults extends StatelessWidget {
  final String? searchedName;
  final List<String>? chosenLocations;
  final VoidCallback onClearFilters;

  const _NoResults({
    required this.searchedName,
    required this.chosenLocations,
    required this.onClearFilters,
  });

  @override
  Widget build(BuildContext context) {
    return Center(
      child: Padding(
        padding: const EdgeInsets.all(24),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            const Icon(Icons.search_off, size: 48),
            const SizedBox(height: 12),
            Text(
              switch (searchedName) {
                final name? => context.l10n.rosterNoResultsFor(name),
                null => context.l10n.rosterNoResults,
              },
              textAlign: TextAlign.center,
              style: Theme.of(context).textTheme.titleMedium,
            ),
            if (chosenLocations case final locations?) ...[
              const SizedBox(height: 4),
              Text(
                context.l10n.rosterInLocations(locations.join(', ')),
                textAlign: TextAlign.center,
                style: Theme.of(context).textTheme.bodySmall,
              ),
            ],
            const SizedBox(height: 16),
            FilledButton.tonal(
              onPressed: onClearFilters,
              child: Text(context.l10n.rosterClearFilters),
            ),
          ],
        ),
      ),
    );
  }
}

final class _StudentsList extends StatelessWidget {
  final List<StudentItemDto> students;

  const _StudentsList(this.students);

  @override
  Widget build(BuildContext context) {
    return ListView.separated(
      padding: const EdgeInsets.fromLTRB(16, 12, 16, 16),
      itemCount: students.length,
      separatorBuilder: (_, _) => const SizedBox(height: 10),
      itemBuilder: (_, index) => StudentCard(students[index]),
    );
  }
}

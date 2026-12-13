import 'dart:async';

import 'package:equatable/equatable.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/rust/roster/adapters/roster_state.dart';
import 'package:sam_bridge/rust/roster/infrastructure/roster_bridge.dart';

/// Answers each load with the next of the given states, and keeps every [filters] event.
///
/// It filters nothing: which students match is Rust's to decide.
class FakeRosterBridge extends Fake implements RosterBridge {
  final List<RosterState> _answers;
  final String _searchedName;
  final StreamController<RosterState> _states = StreamController();
  final List<RosterFilterEvent> filters = [];

  FakeRosterBridge(List<RosterState> answers, {this._searchedName = ''})
    : _answers = [...answers];

  @override
  RosterState state() => const RosterState.idle();

  @override
  Stream<RosterState> states() => _states.stream;

  @override
  String searchedName() => _searchedName;

  @override
  Future<void> open() => load();

  @override
  Future<void> load() async => _states.add(_answers.removeAt(0));

  @override
  void search({required String name}) => filters.add(Searched(name));

  @override
  void clearSearch() => filters.add(const SearchCleared());

  @override
  void chooseLocations({required List<String> locations}) =>
      filters.add(LocationsChosen(locations.toSet()));

  @override
  void removeLocation({required String location}) =>
      filters.add(LocationRemoved(location));

  @override
  void clearFilters() => filters.add(const FiltersCleared());
}

sealed class RosterFilterEvent extends Equatable {
  const RosterFilterEvent();

  @override
  List<Object?> get props => [];
}

final class Searched extends RosterFilterEvent {
  final String name;

  const Searched(this.name);

  @override
  List<Object?> get props => [name];
}

final class SearchCleared extends RosterFilterEvent {
  const SearchCleared();
}

final class LocationsChosen extends RosterFilterEvent {
  final Set<String> locations;

  const LocationsChosen(this.locations);

  @override
  List<Object?> get props => [locations];
}

final class LocationRemoved extends RosterFilterEvent {
  final String location;

  const LocationRemoved(this.location);

  @override
  List<Object?> get props => [location];
}

final class FiltersCleared extends RosterFilterEvent {
  const FiltersCleared();
}

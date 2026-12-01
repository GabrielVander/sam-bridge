import 'package:diacritic/diacritic.dart';
import 'package:equatable/equatable.dart';
import 'package:fuzzy/fuzzy.dart';
import 'package:sam_bridge/roster/adapters/student_list_item.dart';

class StudentFilter extends Equatable {
  final String nameQuery;
  final Set<String> locations;

  const StudentFilter({this.nameQuery = '', this.locations = const {}});

  bool get isEmpty => nameQuery.isEmpty && locations.isEmpty;

  StudentFilter copyWith({String? nameQuery, Set<String>? locations}) =>
      StudentFilter(
        nameQuery: nameQuery ?? this.nameQuery,
        locations: locations == null
            ? this.locations
            : Set.unmodifiable(locations),
      );

  List<StudentListItem> apply(List<StudentListItem> students) {
    final byName = _matchingName(students);
    if (locations.isEmpty) return byName;
    return byName
        .where((student) => locations.contains(student.location))
        .toList();
  }

  static List<String> locationsOf(List<StudentListItem> students) => {
    for (final student in students)
      if (student.location.isNotEmpty) student.location,
  }.toList()..sort();

  List<StudentListItem> _matchingName(List<StudentListItem> students) {
    final query = _normalize(nameQuery);
    if (query.isEmpty) return students;

    final fuzzy = Fuzzy<StudentListItem>(
      students,
      options: FuzzyOptions(
        isCaseSensitive: false,
        threshold: 0.4,
        distance: 100,
        keys: [
          WeightedKey(
            name: 'name',
            getter: (student) => _normalize(student.name),
            weight: 1,
          ),
        ],
      ),
    );
    final results = fuzzy.search(query);
    if (results.isNotEmpty) {
      return results.map((result) => result.item).toList();
    }

    // Fuzzy scoring penalises matches far from the start of the name, so a
    // surname deep into a long name needs a plain substring match instead.
    return students
        .where((student) => _normalize(student.name).contains(query))
        .toList();
  }

  static String _normalize(String text) =>
      removeDiacritics(text).toLowerCase().trim();

  @override
  List<Object?> get props => [nameQuery, locations];
}

import 'package:sam_bridge/roster/adapters/student_list_item.dart';
import 'package:sam_bridge/roster/use_cases/ports/retrieve_students_use_case.dart';

class RosterMapper {
  static List<StudentListItem> toViewModels(List<StudentSummary> students) =>
      students.map(toViewModel).toList();

  static StudentListItem toViewModel(StudentSummary student) => StudentListItem(
    id: student.id,
    name: student.name,
    initial: _initial(student.name),
    location: student.location,
    position: student.position,
    instrument: student.instrument,
    canOpen: student.id.isNotEmpty,
  );

  static String _initial(String name) =>
      name.isEmpty ? '?' : String.fromCharCode(name.runes.first).toUpperCase();
}

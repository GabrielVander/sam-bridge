import 'package:equatable/equatable.dart';
import 'package:sam_bridge/rust/errors/adapters/error_report.dart';
import 'package:sam_bridge/roster/use_cases/ports/instrument.dart';
import 'package:sam_bridge/roster/use_cases/ports/student_position.dart';

typedef RetrieveStudentsUseCase = Future<RetrieveStudentsOutcome> Function();

sealed class RetrieveStudentsOutcome {
  const RetrieveStudentsOutcome();
}

final class StudentsRetrieved extends RetrieveStudentsOutcome with Equatable {
  final List<StudentSummary> students;

  const StudentsRetrieved(this.students);

  @override
  List<Object?> get props => [students];
}

final class RetrieveStudentsFailed extends RetrieveStudentsOutcome
    with Equatable {
  final ErrorReportDto report;

  const RetrieveStudentsFailed(this.report);

  @override
  List<Object?> get props => [report];
}

class StudentSummary extends Equatable {
  final String id;
  final String name;
  final String location;
  final StudentPosition position;
  final ReportedInstrument? instrument;

  const StudentSummary({
    required this.id,
    required this.name,
    required this.location,
    required this.position,
    this.instrument,
  });

  @override
  List<Object?> get props => [id, name, location, position, instrument];
}

import 'package:equatable/equatable.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';

typedef StartApplication<Application> =
    Future<StartupOutcome<Application>> Function();

sealed class StartupOutcome<Application> extends Equatable {
  const StartupOutcome();
}

final class ApplicationStarted<Application>
    extends StartupOutcome<Application> {
  final Application application;

  const ApplicationStarted(this.application);

  @override
  List<Object?> get props => [application];
}

final class StartupFailed<Application> extends StartupOutcome<Application> {
  final ErrorReport report;

  const StartupFailed(this.report);

  @override
  List<Object?> get props => [report];
}

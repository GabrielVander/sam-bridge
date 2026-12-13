import 'package:material_ui/material_ui.dart';
import 'package:sam_bridge/app/use_cases/ports/start_application.dart';
import 'package:sam_bridge/rust/errors/adapters/error_report.dart';

Future<void> launch<Application>({
  required StartApplication<Application> startApplication,
  required Future<Widget> Function(Application application) appOver,
  required Widget Function(ErrorReportDto report, VoidCallback retry)
  failureOver,
}) async {
  switch (await startApplication()) {
    case ApplicationStarted(:final application):
      runApp(await appOver(application));
    case StartupFailed(:final report):
      runApp(
        failureOver(
          report,
          () => launch(
            startApplication: startApplication,
            appOver: appOver,
            failureOver: failureOver,
          ),
        ),
      );
  }
}

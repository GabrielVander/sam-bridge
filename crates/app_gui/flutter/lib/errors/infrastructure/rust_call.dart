import 'package:sam_bridge/errors/infrastructure/error_report_mapper.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';

Future<T> callRust<T>(
  Future<T> Function() call, {
  required T Function(ErrorReport report) whenThrown,
}) async {
  try {
    return await call();
  } catch (error) {
    return whenThrown(ErrorReportMapper.fromThrown(error));
  }
}

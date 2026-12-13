import 'package:sam_bridge/rust/errors/adapters/error_report.dart';

Future<T> callRust<T>(
  Future<T> Function() call, {
  required T Function(ErrorReportDto report) whenThrown,
}) async {
  try {
    return await call();
  } catch (error) {
    return whenThrown(_reportOf(error));
  }
}

ErrorReportDto _reportOf(Object error) => switch (error) {
  final ErrorReportDto reported => reported,
  _ => ErrorReportDto(kind: ErrorKindDto.unknown, details: error.toString()),
};

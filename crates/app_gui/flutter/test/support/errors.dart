import 'package:sam_bridge/errors/use_cases/ports/error_reason.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';
import 'package:sam_bridge/rust/api/error_report.dart';

ErrorReport networkFailure(String details) =>
    ErrorReport(reason: ErrorReason.network, details: details);

ErrorReport unexpectedResponseFailure(String details) =>
    ErrorReport(reason: ErrorReason.unexpectedResponse, details: details);

ErrorReport sessionExpiredFailure(String details) =>
    ErrorReport(reason: ErrorReason.sessionExpired, details: details);

ErrorReport localStorageFailure(String details) =>
    ErrorReport(reason: ErrorReason.localStorage, details: details);

ErrorReport unknownFailure(String details) =>
    ErrorReport(reason: ErrorReason.generic, details: details);

ErrorReportDto dtoOf(ErrorReport report) => ErrorReportDto(
  kind: switch (report.reason) {
    ErrorReason.network => ErrorKindDto.network,
    ErrorReason.unexpectedResponse => ErrorKindDto.unexpectedResponse,
    ErrorReason.sessionExpired => ErrorKindDto.sessionExpired,
    ErrorReason.localStorage => ErrorKindDto.localStorage,
    ErrorReason.generic => ErrorKindDto.unknown,
  },
  details: report.details,
);

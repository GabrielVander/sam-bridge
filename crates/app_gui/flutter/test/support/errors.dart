import 'package:sam_bridge/errors/use_cases/ports/error_reason.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';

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

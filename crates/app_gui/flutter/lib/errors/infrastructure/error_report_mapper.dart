import 'package:sam_bridge/errors/use_cases/ports/error_reason.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';
import 'package:sam_bridge/rust/errors/adapters/error_report.dart';

class ErrorReportMapper {
  static ErrorReport fromThrown(Object error) => switch (error) {
    final ErrorReportDto reported => fromDto(reported),
    _ => ErrorReport(reason: ErrorReason.generic, details: error.toString()),
  };

  static ErrorReport fromDto(ErrorReportDto dto) =>
      ErrorReport(reason: _reason(dto.kind), details: dto.details);

  static ErrorReason _reason(ErrorKindDto kind) => switch (kind) {
    ErrorKindDto.network => ErrorReason.network,
    ErrorKindDto.unexpectedResponse => ErrorReason.unexpectedResponse,
    ErrorKindDto.sessionExpired => ErrorReason.sessionExpired,
    ErrorKindDto.localStorage => ErrorReason.localStorage,
    ErrorKindDto.unknown => ErrorReason.generic,
  };
}

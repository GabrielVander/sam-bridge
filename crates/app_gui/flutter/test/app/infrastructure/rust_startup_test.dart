import 'package:flutter_rust_bridge/flutter_rust_bridge.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/app/infrastructure/rust_startup.dart';
import 'package:sam_bridge/app/use_cases/ports/start_application.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_reason.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';
import 'package:sam_bridge/rust/errors/adapters/error_report.dart';

void main() {
  test('an application Rust builds is started', () async {
    final startup = RustStartup(
      loadBridge: () async {},
      buildApplication: () async => 'the application',
    );

    final outcome = await startup.start();

    expect(outcome, const ApplicationStarted('the application'));
  });

  test('a failure Rust reports keeps its reason and details', () async {
    final startup = RustStartup<String>(
      loadBridge: () async {},
      buildApplication: () async => throw const ErrorReportDto(
        kind: ErrorKindDto.localStorage,
        details: 'Permission denied',
      ),
    );

    final outcome = await startup.start();

    expect(
      outcome,
      const StartupFailed<String>(
        ErrorReport(
          reason: ErrorReason.localStorage,
          details: 'Permission denied',
        ),
      ),
    );
  });

  test('a panic is a generic failure naming the error', () async {
    final startup = RustStartup<String>(
      loadBridge: () async {},
      buildApplication: () async => throw PanicException('out of bounds'),
    );

    final outcome = await startup.start();

    expect(
      outcome,
      const StartupFailed<String>(
        ErrorReport(
          reason: ErrorReason.generic,
          details: 'PanicException(out of bounds)',
        ),
      ),
    );
  });

  test(
    'a bridge that cannot be loaded is a generic failure naming the error',
    () async {
      final startup = RustStartup(
        loadBridge: () async => throw ArgumentError('no libapp_gui.so'),
        buildApplication: () async => 'the application',
      );

      final outcome = await startup.start();

      expect(
        outcome,
        const StartupFailed<String>(
          ErrorReport(
            reason: ErrorReason.generic,
            details: 'Invalid argument(s): no libapp_gui.so',
          ),
        ),
      );
    },
  );
}

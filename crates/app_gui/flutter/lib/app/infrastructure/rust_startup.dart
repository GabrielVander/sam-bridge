import 'package:sam_bridge/app/use_cases/ports/start_application.dart';
import 'package:sam_bridge/errors/infrastructure/rust_call.dart';

class RustStartup<Application> {
  final Future<void> Function() _loadBridge;
  final Future<Application> Function() _buildApplication;

  RustStartup({required this._loadBridge, required this._buildApplication});

  Future<StartupOutcome<Application>> start() => callRust(() async {
    await _loadBridge();

    return ApplicationStarted(await _buildApplication());
  }, whenThrown: StartupFailed.new);
}

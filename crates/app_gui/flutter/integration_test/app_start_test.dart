import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:integration_test/integration_test.dart';
import 'package:sam_bridge/authentication/infrastructure/login_screen.dart';
import 'package:sam_bridge/main.dart';

// Runs the built app, so FRB loads the Rust library from where the platform bundles it.
void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  testWidgets('the bundled app starts on the login screen', (tester) async {
    await startSamBridge(dataDirectory: _emptyDataDirectory());
    await tester.pumpAndSettle();

    expect(find.byType(LoginScreen), findsOneWidget);
  });
}

// Holds no remembered credential, so starting never logs in to the real SAM.
String _emptyDataDirectory() {
  final Directory directory = Directory.systemTemp.createTempSync('sam_bridge');
  addTearDown(() => directory.deleteSync(recursive: true));

  return directory.path;
}

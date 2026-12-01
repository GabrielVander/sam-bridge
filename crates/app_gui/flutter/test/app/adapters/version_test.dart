import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/app/adapters/version.dart';

void main() {
  test('formatVersion joins the version and build number', () {
    expect(formatVersion(version: '1.2.3', buildNumber: '45'), 'v1.2.3+45');
  });
}

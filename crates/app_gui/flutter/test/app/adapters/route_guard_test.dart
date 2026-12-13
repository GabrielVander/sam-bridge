import 'package:flutter_test/flutter_test.dart';
import 'package:sam_bridge/app/adapters/route_guard.dart';

void main() {
  test('sends a signed-out user heading for the students to login', () {
    expect(
      redirectFor(Destination.students, isSignedIn: false),
      Destination.login,
    );
  });

  test('lets a signed-out user reach login and settings', () {
    expect(redirectFor(Destination.login, isSignedIn: false), isNull);
    expect(redirectFor(Destination.settings, isSignedIn: false), isNull);
  });

  test('sends a signed-in user heading for login to the students', () {
    expect(
      redirectFor(Destination.login, isSignedIn: true),
      Destination.students,
    );
  });

  test('lets a signed-in user reach the students and settings', () {
    expect(redirectFor(Destination.students, isSignedIn: true), isNull);
    expect(redirectFor(Destination.settings, isSignedIn: true), isNull);
  });
}

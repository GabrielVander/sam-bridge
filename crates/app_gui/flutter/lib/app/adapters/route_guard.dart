Destination? redirectFor(Destination requested, {required bool isSignedIn}) =>
    switch ((isSignedIn, requested)) {
      (true, Destination.login) => Destination.students,
      (false, Destination.students) => Destination.login,
      _ => null,
    };

enum Destination { login, settings, students }

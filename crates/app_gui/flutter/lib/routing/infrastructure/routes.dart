abstract final class Routes {
  static const String login = '/login';
  static const String students = '/students';
  static const String settings = '/settings';

  static String student(String id) => '$students/$id';

  static String testRequest(String studentId) =>
      '${student(studentId)}/test-request';
}

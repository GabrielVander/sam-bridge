import 'package:sam_bridge/authentication/use_cases/ports/login_use_case.dart';
import 'package:sam_bridge/authentication/use_cases/ports/logout_use_case.dart';
import 'package:sam_bridge/authentication/use_cases/ports/restore_session_use_case.dart';
import 'package:sam_bridge/errors/use_cases/ports/error_report.dart';

import 'pending.dart';

LoginOutcome loggedIn() => const LoggedIn();

LoginOutcome loggedInWithoutRemembering(ErrorReport report) =>
    LoggedInWithoutRemembering(report);

LoginOutcome loginRejected() => const InvalidEmailOrPassword();

LoginOutcome loginFailed(ErrorReport report) => LoginFailed(report);

RestoreSessionOutcome sessionRestored() => const SessionRestored();

RestoreSessionOutcome noSavedSession() => const NoSessionToRestore();

RestoreSessionOutcome restoreFailed(ErrorReport report) =>
    RestoreSessionFailed(report);

Pending<RestoreSessionOutcome> pendingRestore() => Pending();

LogoutOutcome loggedOut() => const LoggedOut();

LogoutOutcome logoutFailed(ErrorReport report) => LogoutFailed(report);

LoginUseCase loginAnswering(LoginOutcome outcome) =>
    ({required email, required password}) async => outcome;

import 'package:sam_bridge/rust/errors/adapters/error_report.dart';
import 'package:sam_bridge/l10n/app_localizations.dart';

extension ErrorMessage on AppLocalizations {
  String errorMessage(ErrorKindDto kind) => switch (kind) {
    ErrorKindDto.network => errorNetwork,
    ErrorKindDto.unexpectedResponse => errorUnexpectedResponse,
    ErrorKindDto.sessionExpired => errorSessionExpired,
    ErrorKindDto.localStorage => errorLocalStorage,
    ErrorKindDto.unknown => errorGeneric,
  };
}

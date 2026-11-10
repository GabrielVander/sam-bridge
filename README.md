# SAM Bridge

A cross-platform application built with Flutter and Rust that bridges the SAM
(Sistema de Administração Musical) portal. Flutter Rust Bridge (FRB) offloads
stateful HTTP sessions, HTML parsing, and business orchestration to Rust,
while the Flutter side stays a thin presentation layer.

## Architecture

The project follows Test-Driven Development and applies concepts of Clean
Architecture (organized as Vertical Slices) and Domain-Driven Design.

Dependencies point inward: presentation → application → domain.
Infrastructure implements core-defined gateway ports; the core never knows
about HTTP or HTML.

```plantuml
@startuml
title SAM Bridge Component Diagram

component "gui_application::flutter" as ui <<Main + Infrastructure>>
component gui_application <<Adapter>>
component authentication <<Domain + Application + Adapter>>
component student <<Domain + Application>>
component sam_portal <<Adapter + Infrastructure>>
component evaluation_form_pdf <<Adapter + Infrastructure>>

ui --> gui_application

gui_application --> authentication
gui_application --> student
gui_application --> sam_portal
gui_application --> evaluation_form_pdf

sam_portal --> authentication
sam_portal --> student

evaluation_form_pdf --> student
@enduml
```

`ui` is the true composition root (`main.dart` calls `RustLib.init()`, builds the
facade, and wires the widget tree), so it owns `<<Main>>`; `gui_application`
exposes an `ApplicationFacade` that translates use cases into FRB-friendly
DTOs, making it an `<<Adapter>>` for the delivery mechanism rather than the
outermost layer. `sam_portal` and `evaluation_form_pdf` implement gateway ports declared by
`authentication` and `student` (dependency inversion), which is why the arrows
point from adapter to domain and never the reverse. `authentication` also holds
the encrypted file store that implements its own credential store ports.

### Authentication flows

Each port appears in the lane of the crate that implements it; the trait itself
is declared by `authentication`. Errors travel as `{ kind, details }` up to
`ApplicationFacade`, which turns them into an `ErrorReportDto`.

Logging in authorizes the credential against SAM and only then remembers it.
Failing to remember it still logs the user in.

```plantuml
@startuml
title SAM Bridge Login Sequence

actor User
box "gui_application::flutter"
  participant LoginScreen <<Widget>>
  participant AuthPresenter <<Presenter>>
end box
box "gui_application"
  participant ApplicationFacade <<Adapter>>
end box
box "authentication"
  participant LoginAndRememberCredentialsUseCase as login <<Use Case>>
  participant SaveCredentialGateway as storage <<Port>>
end box
box "sam_portal"
  participant AuthorizeCredentialGateway as authorizer <<Port>>
  participant SamClient
end box
participant "SAM portal" as portal

User -> LoginScreen : submit email and password
LoginScreen -> AuthPresenter : submitLogin(email, password)

alt email or password empty
  AuthPresenter --> LoginScreen : emit AuthMissingFields
else
  AuthPresenter --> LoginScreen : emit AuthLoading
  AuthPresenter -> ApplicationFacade : login(email, password)\nawaited across FRB
  ApplicationFacade -> login : execute(email, password)
  login -> authorizer : authorize(credential)
  authorizer -> SamClient : login(credentials)
  note right of SamClient
    Discards cached reads:
    the session may now
    belong to another user
  end note
  SamClient -> portal : POST /autenticar\n(cookie store keeps the session)
  portal --> SamClient : response

  alt 303 See Other
    SamClient --> authorizer : Ok
    authorizer --> login : Authorized
    login -> storage : save(credential)
    note right of storage : Encrypted file (cocoon)

    alt saved
      storage --> login : Ok
      login --> ApplicationFacade : LoggedIn
      ApplicationFacade --> AuthPresenter : Successful
      AuthPresenter --> LoginScreen : emit AuthSuccess
    else storage failed
      storage --> login : SaveCredentialGatewayError
      login --> ApplicationFacade : LoggedInWithoutRemembering
      ApplicationFacade --> AuthPresenter : SuccessfulWithoutRemembering { report }
      AuthPresenter --> LoginScreen : emit AuthSuccess(notRemembered)
    end

  else 200 with the invalid credentials marker
    SamClient --> authorizer : InvalidCredentials
    authorizer --> login : Unauthorized
    login --> ApplicationFacade : InvalidEmailOrPassword
    ApplicationFacade --> AuthPresenter : InvalidEmailOrPassword
    AuthPresenter --> LoginScreen : emit AuthUnauthorized

  else network failure or unexpected response
    SamClient --> authorizer : SamClientError
    authorizer --> login : AuthorizationError { kind, details }
    login --> ApplicationFacade : UnableToPerformAuthorization
    ApplicationFacade --> AuthPresenter : Failure { report }
    AuthPresenter --> LoginScreen : emit AuthFailure(report)
  end
end
@enduml
```

At startup, `main.dart` restores the session before running the app. Credentials
that SAM rejects are cleared, and no failure here keeps the user from reaching
the login form.

```plantuml
@startuml
title SAM Bridge Session Restore Sequence

box "gui_application::flutter"
  participant main <<Main>>
  participant AuthPresenter <<Presenter>>
end box
box "gui_application"
  participant ApplicationFacade <<Adapter>>
end box
box "authentication"
  participant RestoreSessionUseCase as restore <<Use Case>>
  participant LoadCredentialGateway as loader <<Port>>
  participant ClearCredentialGateway as clearer <<Port>>
end box
box "sam_portal"
  participant AuthorizeCredentialGateway as authorizer <<Port>>
end box

main -> AuthPresenter : restoreSession()
AuthPresenter -> ApplicationFacade : restoreSession()\nawaited across FRB
ApplicationFacade -> restore : execute()
restore -> loader : load()

alt nothing stored, or undecryptable
  loader --> restore : None
  restore --> ApplicationFacade : NoStoredCredentials
  ApplicationFacade --> AuthPresenter : NotAvailable
  AuthPresenter -> AuthPresenter : emit AuthIdle
else credential loaded
  loader --> restore : credential
  restore -> authorizer : authorize(credential)
  note right of authorizer : Same SAM login as\nthe Login Sequence

  alt Authorized
    authorizer --> restore : Authorized
    restore --> ApplicationFacade : Restored
    ApplicationFacade --> AuthPresenter : Restored
    AuthPresenter -> AuthPresenter : emit AuthSuccess
  else Unauthorized
    authorizer --> restore : Unauthorized
    restore -> clearer : clear()
    clearer --> restore : Ok, or ClearCredentialGatewayError
    restore --> ApplicationFacade : CredentialsRejected, or\nUnableToClearRejectedCredentials
    ApplicationFacade --> AuthPresenter : NotAvailable
    AuthPresenter -> AuthPresenter : emit AuthIdle
  else unable to authorize
    authorizer --> restore : AuthorizationError { kind, details }
    restore --> ApplicationFacade : UnableToPerformOperation
    ApplicationFacade --> AuthPresenter : Failure { report }
    AuthPresenter -> AuthPresenter : emit AuthIdle
    note right of AuthPresenter : A failed restore never\nblocks startup
  end
end

AuthPresenter --> main
main -> main : runApp
@enduml
```

## Development

Common commands (from the repository root unless noted):

```sh
# Rust
cargo fmt --all
cargo test --workspace
cargo clippy --workspace --all-targets
cargo llvm-cov nextest --workspace --summary-only --ignore-filename-regex 'frb_generated\.rs|/tests/support/'

# Flutter (inside crates/gui_application/flutter)
flutter pub get
dart format .
flutter analyze
flutter test
flutter run linux
flutter build linux --debug     # rm -rf build/linux if CMake cache goes stale

# Both stacks (repository root): combined line-coverage percentage
scripts/coverage.sh

# Regenerate FRB bindings after changing anything under crates/gui_application/src/api/
cd crates/gui_application/flutter && flutter_rust_bridge_codegen generate
```

## Localization

The UI speaks Brazilian Portuguese and English, chosen from the OS language:
any Portuguese locale gets Portuguese, everything else gets English.
Translations live in `crates/gui_application/flutter/lib/l10n/app_<language>.arb`,
with `app_pt.arb` as the template. Mappers hand widgets enums and dates, and
widgets turn them into text through `context.l10n`.

To add or change a message, edit every ARB file (a test checks they share the
same keys) and regenerate the committed bindings:

```sh
cd crates/gui_application/flutter && flutter gen-l10n
```

To add a language, add `app_<language>.arb`. When the OS language is not
supported, Flutter falls back to the first entry of the generated
`supportedLocales`, which gen-l10n sorts alphabetically, so a new language
sorting before `en` must come with a `localeResolutionCallback` to keep English
as the fallback.

## Contributing

The general engineering principles (commits, Clean Code, Clean Architecture,
Canon TDD) are in `CLAUDE.md`. The conventions below are specific to this
project.

### Crates

Each bounded context is one crate, holding its domain, use cases, and the
adapters only it uses. `sam_portal` serves both contexts, so it is a crate of its
own.

```
crates/
  authentication/                       the authentication context
  student/core/                         domain, use cases, ports
  student/evaluation_form_pdf/          fills the evaluation form
  sam_portal/                           SAM gateways for both contexts
  shared_kernel/
  gui_application/                      FRB adapter and the Flutter app
```

- `authentication`: credential domain and use cases, organised as vertical
  slices (`<slice>/{domain,application/{gateways,use_cases},adapters/gateways}`).
  Its `remembered_credentials` slice holds the encrypted file store (cocoon).
- `student/core`: domain and use cases, organised as vertical slices
  (`<slice>/{domain,application/{gateways,use_cases}}`).
- `shared_kernel`: `FailureKind`, shared by both contexts.
- `sam_portal`: implements the gateways (reqwest and scraper).
- `evaluation_form_pdf`: fills the bundled PDF template (lopdf).
- `gui_application`: FRB adapter. `src/api/` is the only module FRB scans.
  `src/composition.rs` wires everything and is invisible to Dart.

Context crates declare gateway ports and never know about HTTP or HTML. They
must never depend on `sam_portal`, `evaluation_form_pdf` or `gui_application`.
Inside a context crate, `domain/` and `application/` never import from
`adapters/`.

The bounded contexts are `authentication` and `student`, and `shared_kernel`
holds only what both genuinely share. Code uses the domain's ubiquitous language
in English. User-facing text (pt-BR and English) appears only in the ARB files.
The exception is the evaluation form, a fixed-language pt-BR document whatever
the app language: its instrument names and file name live in the
`evaluation_form_pdf` crate.

### Design conventions

- Humble Presenter (Humble Object): presenters hold all presentation logic and
  state and expose ready-to-render view models. Widgets only render the view
  model and forward user events to the presenter, with no decisions of their
  own.
- YAGNI: build only what a current test or requirement needs. No speculative
  parameters, abstractions, extension points or configuration.
- KISS: prefer the simplest design that works, and add indirection only when it
  removes real complexity.
- DRY: every piece of knowledge has a single, authoritative representation.
  Remove duplicated knowledge, not code that merely looks alike but would change
  for different reasons.
- Use GoF patterns only when a concrete problem calls for one.
- Step Down Rule, in Rust and Dart alike: each public function comes first,
  followed by the functions it calls. Tests come first, then their helpers. A
  type comes after the code that composes, returns or emits it (a presenter
  before its states, an outcome DTO before the DTOs it holds). A sealed base
  precedes its variants, a trait its implementations, a widget its `State`, and
  a type keeps its `impl` blocks. Named constants stay at the top of the file,
  below the imports.

### Rust

- Tests are integration tests in each crate's `tests/` folder, against the public
  API.
  SAM HTTP is faked with wiremock.
- Shared test helpers live in each crate's `tests/support/helpers.rs`, loaded
  with `#[path = "support/helpers.rs"] mod support;`. A top-level
  `tests/support.rs` would compile as its own test binary.
- Clippy is strict: pedantic and nursery, and it denies
  unwrap/expect/panic/indexing/`as`/arithmetic side effects outside tests. Shared
  test helpers that are not `#[test]` fns return `Option` or `Result` instead of
  panicking.
- Rust is a dated nightly pinned in `rust-toolchain.toml` and
  `crates/gui_application/rust-toolchain.toml`. Keep the two in sync. The Flutter
  build rejects a bare `nightly` channel, so the pin must stay dated.

### Bridge rules (`crates/gui_application/src/api/`)

- Bridge types take a `Dto` suffix. Enums use struct variants
  (`Success { students }`), never tuple variants.
- Send enums and `DateDto` across the bridge, never preformatted strings. Dart
  mappers turn DTOs into semantic view models (enums, `DateTime`). Widgets
  resolve user-facing text through `context.l10n` and format dates with the
  current locale.
- Errors cross as `ErrorReportDto { kind, details }`. Every error-to-report
  mapping is in `api/error_report.rs`. `details` is the error source chain and
  must never contain credentials.
- `ApplicationFacade` methods are one-liners that hold use cases, never gateways.

### Flutter

- Each feature folder (`authentication/`, `roster/`, `lessons/`, ...) shows its
  layers: `application/ports/` (use-case typedefs), `adapters/` (presenters,
  mappers, view models) and `ui/` (screens and widgets).
- `test/` mirrors the feature and layer folders of `lib/`.
- Tests keep FRB types inside `test/support/`.
- Tests find widgets by label, tooltip or text, never by position.
- Timer-based code needs an explicit `pump(Duration)`, because `pumpAndSettle`
  won't advance timers.

### Before committing

- Run the formatters listed under Development, even when they change code you
  did not touch.
- Coverage targets 100% of hand-written lines, measured by `scripts/coverage.sh`.
- Regenerate and commit the FRB bindings after changing anything under
  `crates/gui_application/src/api/`, and the localizations after changing an ARB
  file.
- Commit scopes in use: `auth`, `student`, `sam`, `evaluation_form`, `gui`,
  `docs`, `tooling` (toolchains and dependencies).

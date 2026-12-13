# SAM Bridge

A cross-platform application built with Flutter and Rust that bridges the SAM
(Sistema de Administração Musical) portal. Flutter Rust Bridge (FRB) offloads
stateful HTTP sessions, HTML parsing, and business orchestration to Rust,
while the Flutter side stays a thin presentation layer.

## Principles

- **Canon TDD** (Kent Beck): write the list of test scenarios first, then turn
  one into a failing test at a time. Coverage targets 100% of hand-written
  lines, and failure paths are covered by injecting dependencies.
- **Preparatory Refactoring** (Kent Beck): make the change easy, then make the
  easy change.
- **Clean Code** (Robert C. Martin): the whole book. The smells of chapter 17
  are defects.
- **Clean Architecture** (Robert C. Martin): the Dependency Rule, package by
  component, and Screaming Architecture.
- **Domain-Driven Design** (Eric Evans): bounded contexts and ubiquitous
  language, used where the domain earns them.
- **Commits**: small, each one building and green, with the message
  `(<scope>) <Imperative summary>`. Refactoring and behaviour changes go in
  separate commits.

## Architecture

Source dependencies point only inward. Each bounded context is one component: a
crate holding its use cases and the adapters only it uses, organised as vertical
slices (`<slice>/{entities,use_cases,adapters}`).

| Circle | Holds | Lives in |
|---|---|---|
| Entities | Entities, value objects, domain services | `<context>/src/<slice>/entities/` |
| Use Cases | Use cases, gateway ports, the Dart use-case ports and the outcomes they return | `<context>/src/<slice>/use_cases/`, `flutter/lib/<feature>/use_cases/` |
| Adapters | Gateway implementations, the SAM client port, facade and DTOs, presenters, mappers and view models | `<context>/src/<slice>/adapters/`, `lib_sam_portal/src/<slice>/adapters/`, `lib_sam_portal/src/portal/adapters/`, `app_gui/src/api/`, `flutter/lib/<feature>/adapters/` |
| Infrastructure | HTTP and HTML (reqwest, scraper), FRB and its Dart bridge adapters, widgets, the Main components | `lib_sam_portal/src/portal/infrastructure/`, `lib_sam_portal/src/infrastructure/`, `app_gui/src/infrastructure/`, `flutter/lib/<feature>/infrastructure/`, `flutter/lib/main.dart` |

```plantuml
@startuml
title SAM Bridge Component Diagram

component "app_gui::flutter" as ui <<Infrastructure + Adapters>>
component app_gui <<Adapters + Infrastructure>>
component lib_authentication <<Entities + Use Cases + Adapters>>
component lib_student <<Entities + Use Cases>>
component lib_sam_portal <<Adapters + Infrastructure>>

ui --> app_gui

app_gui --> lib_authentication
app_gui --> lib_student
app_gui --> lib_sam_portal

lib_sam_portal --> lib_authentication
lib_sam_portal --> lib_student
@enduml
```

```
crates/
  lib_authentication/   the authentication context, with the encrypted credential store (cocoon)
  lib_student/          the student context
  lib_sam_portal/       SAM gateways for both contexts (reqwest, scraper)
  app_gui/              FRB facade, Rust composition root and the Flutter app
```

- Context crates declare gateway ports and never know about HTTP or HTML. They
  never depend on `lib_sam_portal`, `app_gui` or each other. Each gateway error
  names its failures as explicit variants (`StudentGatewayError::Transient`,
  `UnexpectedResponse`, `SessionExpired`, each with `details`).
  `AuthorizationError` has no `SessionExpired`: an expired session during login
  means the credential is unauthorized.
- A context crate's slices are private. Its public API is the explicit list of
  names `lib.rs` re-exports (`lib_student::Student`,
  `lib_authentication::LoginAndRememberCredentialsUseCase`), so its internal layout
  can change without breaking callers. `lib_sam_portal` exposes only `SamPortal`,
  its configuration and `error_chain`.
- This is package by component (Simon Brown, Clean Architecture ch. 34) combined
  with ports and adapters for SAM: the gateway ports stay public because
  `lib_sam_portal` implements them, so both contexts can share one SAM session,
  HTTP client and HTML parser.
- Inside a context crate, `entities/` and `use_cases/` never import from
  `adapters/`.
- A slice holds only the layers it has. Never create an empty layer folder.
- There are two Main components. `src/infrastructure/composition.rs` wires the
  Rust side, and `src/infrastructure/startup.rs` is the entry Dart calls at
  startup. `main.dart` wires the Dart side and decides nothing: `RustStartup`
  turns every startup failure into an outcome, and `launch` shows the app or the
  failure screen.
- Code uses the domain's ubiquitous language in English. User-facing text (pt-BR
  and English) appears only in the ARB files.

## Development

Common commands (from the repository root unless noted):

```sh
# Rust
cargo fmt --all
cargo test --workspace
cargo clippy --workspace --all-targets
cargo llvm-cov nextest --workspace --summary-only --ignore-filename-regex 'frb_generated\.rs'

# Flutter (inside crates/app_gui/flutter)
flutter pub get
dart format .
flutter analyze
flutter test
flutter run linux
flutter build linux --debug     # rm -rf build/linux if CMake cache goes stale

# Both stacks (repository root): combined line-coverage percentage
scripts/coverage.sh

# Regenerate FRB bindings after changing crates/app_gui/src/api/ or src/infrastructure/startup.rs
cd crates/app_gui/flutter && flutter_rust_bridge_codegen generate
```

## Localization

The UI speaks Brazilian Portuguese and English, chosen from the OS language:
any Portuguese locale gets Portuguese, everything else gets English.
Translations live in `crates/app_gui/flutter/lib/l10n/app_<language>.arb`,
with `app_pt.arb` as the template. Mappers hand widgets enums and dates, and
widgets turn them into text through `context.l10n`.

To add or change a message, edit every ARB file (a test checks they share the
same keys) and regenerate the committed bindings:

```sh
cd crates/app_gui/flutter && flutter gen-l10n
```

The generated bindings are excluded from analysis. Apps register
`localizationsDelegates` from `l10n.dart`, not the generated list: gen-l10n
still names the deprecated SDK Material and Cupertino delegates, while the UI
runs on the `material_ui` package.

To add a language, add `app_<language>.arb`. When the OS language is not
supported, Flutter falls back to the first entry of the generated
`supportedLocales`, which gen-l10n sorts alphabetically, so a new language
sorting before `en` must come with a `localeResolutionCallback` to keep English
as the fallback.

## Conventions

### Code order

The Step Down Rule applies to Rust and Dart alike. Each public function comes
first, followed by the functions it calls. Tests come first, then their helpers.
A type comes after the code that composes, returns or emits it (a presenter
before its states, an outcome DTO before the DTOs it holds). A sealed base
precedes its variants, a trait its implementations and a widget its `State`. A
type keeps its `impl` blocks next to it. Named constants stay at the top of the
file, below the imports.

### Tests

Tests are the low-level documentation of the code, in both stacks.

- A test reads build, operate, check, is named after the rule it documents and
  states only the values that matter to that rule.
- Each rule is documented in full at the innermost boundary that owns it. Outer
  tests keep one example that proves the wiring.
- The Testing API (Clean Architecture ch. 28) of the Rust side is
  `build_application_with`, which composes the real application against a fake
  SAM, and `UseCases`, which puts an `ApplicationFacade` over fake use cases.
- There is no `support` folder or file. A helper lives in the test that uses it.

### Rust

- Follow the Rust API Guidelines, Clippy, `rustfmt` and the 2018+ module layout
  (no `mod.rs`).
- Expose only a crate's public API with `pub`. Everything else is `pub(crate)`
  or private.
- Tests are integration tests in each crate's `tests/` folder, against the public
  API. Never widen that API for a test: reach entities and domain services
  through the use case that owns them.
  SAM HTTP is faked with wiremock.
- Test files are self-contained: tests first, then their own helpers and fakes.
- Clippy is strict: pedantic and nursery, and it denies
  unwrap/expect/panic/indexing/`as`/arithmetic side effects outside tests. So that
  helpers return plain values, a test file may start with
  `#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]`, naming
  only the lints it needs.
- `exploring_the_sam_site.rs` holds the learning tests that pin how the real SAM
  behaves. They are ignored by default; the file says how to run them.
- Rust is an exact stable version pinned in `rust-toolchain.toml` and
  `crates/app_gui/rust-toolchain.toml`. Keep the two in sync.

### Bridge rules (`crates/app_gui/src/api/`)

- FRB scans only the modules `rust_input` lists in `flutter_rust_bridge.yaml`:
  `src/api/` and `src/infrastructure/startup.rs`. `src/api/` never imports from
  `src/infrastructure/`.
- Send only what a screen uses.
- Bridge types take a `Dto` suffix. Enums use struct variants
  (`Success { students }`), never tuple variants.
- Send enums and `DateDto` across the bridge, never preformatted strings.
  Widgets resolve user-facing text through `context.l10n` and format dates with
  the current locale.
- On the Dart side, FRB types appear only in `flutter/lib/main.dart` and the
  bridge adapters `flutter/lib/<feature>/infrastructure/rust_*.dart`
  (with `errors/infrastructure/`). Each adapter wraps facade tear-offs, maps
  DTOs into the outcomes its use-case ports declare (enums, `DateTime`) and
  turns a thrown bridge error into the failure outcome, through `callRust`.
- Errors cross as `ErrorReportDto { kind, details }`. Every error-to-report
  mapping is in `errors/adapters/error_report.rs`, except the startup one in
  `infrastructure/startup.rs`. `details` is the error source chain and
  must never contain credentials.
- `ApplicationFacade` methods are one-liners that hold use cases, never gateways.

### Flutter

- Presenters hold all presentation logic and state, and expose ready-to-render
  view models (Humble Object). Widgets only render the view model and forward
  user events to the presenter, with no decisions of their own.
- Each feature folder (`authentication/`, `roster/`, `lessons/`, ...) shows its
  layers: `use_cases/ports/` (use-case typedefs, the sealed outcomes they
  return and the values those carry), `adapters/` (presenters, mappers, view
  models) and `infrastructure/` (screens, widgets and the Rust bridge adapter).
- Presenters switch exhaustively over port outcomes and never catch: failures
  arrive as outcomes.
- `test/` mirrors the feature and layer folders of `lib/`, but tests go
  through stable boundaries: presenters, screens and design-system widgets.
  Never write a test file for a widget or value private to one screen or
  presenter; test it through its owner, so a refactor breaks no test.
- FRB types appear only in the bridge adapters' tests
  (`test/<feature>/infrastructure/rust_*_test.dart`). Those tests fake Rust,
  except `rust_bridge_test.dart`, which loads the real library (Linux only).
  Never log in there: it talks to the real SAM.
- A helper that several tests share lives in its feature's test folder, named
  after what it offers (`app/fake_app.dart`, `roster/roster_screen.dart`).
- Tests find widgets by label, tooltip or text, never by position. Where an icon
  is the only signal, one named finder holds it (`achievedMark`).
- Timer-based code needs an explicit `pump(Duration)`, because `pumpAndSettle`
  won't advance timers.

### Before committing

- Run the formatters listed under Development, even when they change code you
  did not touch.
- Run `scripts/coverage.sh` to check coverage.
- Regenerate and commit the FRB bindings after changing a module FRB scans, and
  the localizations after changing an ARB file.
- Commit scopes in use: `auth`, `student`, `sam`, `gui`, `docs`, `tooling`
  (toolchains and dependencies).

# SAM Bridge

A cross-platform application built with Flutter and Rust that bridges the SAM
(Sistema de Administração Musical) portal. Flutter Rust Bridge (FRB) offloads
stateful HTTP sessions, HTML parsing, business orchestration and the presenters
of the login, roster, lessons and test request screens to Rust, while Flutter
renders their states and forwards events. From a student's page it drafts the
"Pedido de Teste para Músico" from SAM data and typesets it as a PDF with Typst.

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
| Use Cases | Use cases and the gateway ports they call | `<context>/src/<slice>/use_cases/` |
| Adapters | Gateway implementations, the gateway ports presenters call, the SAM client port, presenters, their states and DTOs | `<context>/src/<slice>/adapters/`, `lib_sam_portal/src/<slice>/adapters/`, `lib_sam_portal/src/site/adapters/`, `app_gui/src/<feature>/adapters/`, `flutter/lib/<feature>/adapters/` |
| Infrastructure | HTTP and HTML (reqwest, scraper), the FRB bridges, widgets, `RustPresenter`, the route paths, the Main components | `lib_sam_portal/src/site/infrastructure/`, `lib_sam_portal/src/portal/infrastructure/`, `app_gui/src/<feature>/infrastructure/`, `app_gui/src/app/infrastructure/`, `flutter/lib/<feature>/infrastructure/`, `flutter/lib/presentation/infrastructure/`, `flutter/lib/routing/infrastructure/`, `flutter/lib/main.dart` |

```plantuml
@startuml
title SAM Bridge Component Diagram

component "app_gui::flutter" as ui <<Infrastructure + Adapters>>
component app_gui <<Adapters + Infrastructure>>
component lib_authentication <<Entities + Use Cases + Adapters>>
component lib_student <<Entities + Use Cases>>
component lib_test_request <<Entities + Use Cases + Adapters>>
component lib_sam_portal <<Adapters + Infrastructure>>

ui --> app_gui

app_gui --> lib_authentication
app_gui --> lib_student
app_gui --> lib_test_request
app_gui --> lib_sam_portal

lib_sam_portal --> lib_authentication
lib_sam_portal --> lib_student
@enduml
```

```
crates/
  lib_authentication/   the authentication context, with the encrypted credential store (cocoon)
  lib_student/          the student context
  lib_test_request/     the test request context, with the form typeset by Typst
  lib_sam_portal/       SAM gateways for both contexts (reqwest, scraper)
  app_gui/              presenters, FRB bridges, Rust composition root and the Flutter app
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
- Gateways are Data Gateways (Clean Architecture ch. 22 and 23), so every
  gateway implementation is an interface adapter and lives in
  `adapters/gateways/`, even when it uses the framework or driver it adapts
  (the file system, the clock, cocoon, Typst, `shared_preferences`,
  `printing`). A port lives in the `gateways/` folder of the layer that calls
  it: `use_cases/gateways/` for a use case, `adapters/gateways/` for a
  presenter or a widget. Infrastructure holds only frameworks, drivers and the
  Main components; `site/infrastructure/` in `lib_sam_portal` is the HTTP and
  HTML driver behind `SamClient`, which the SAM gateways share.
- A slice holds only the layers it has. Never create an empty layer folder.
- A layer folder never stands directly under `src/` or `lib/`. Code that wires
  every slice has a slice of its own: `app` in `app_gui` and in Flutter, and
  `portal` in `lib_sam_portal`, which composes the gateways over `site`, the
  client of the SAM website.
- `lib_test_request` owns its form: the Typst template, fonts and logo live in
  `assets/` and are embedded into the binary, so typesetting needs no files or
  TeX installation on any platform. `app_gui` adapts the student context to its
  `StudentRecordGateway`, because contexts never depend on each other.
- The login, roster, lessons and test request screens follow the Humble Object
  pattern, with the bridge between presenter and view:

  ```
  widget ──event──> <feature>/infrastructure/*_bridge.rs ──> presenter ──> use case
  widget <──state── RustPresenter <──stream── StateStream <─────┘
  ```
- There are two Main components. `src/app/infrastructure/composition.rs` wires
  the Rust side into an `Application`, and `src/app/infrastructure/startup.rs` is
  the entry Dart calls at startup. `main.dart` wires the Dart side and decides nothing: `RustStartup`
  turns every startup failure into an outcome, and `launch` shows the app or the
  failure screen.
- Nothing but the entry point depends on Main (Clean Architecture ch. 26), so no
  slice imports `app` in either stack. What the features share lives in slices
  of its own: `presentation` (`StateStream` in Rust, `RustPresenter` in Dart)
  and `routing` (the route paths screens navigate to).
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
flutter test integration_test -d linux   # starts the built app, loading Rust as shipped
flutter run linux
flutter build linux --debug     # rm -rf build/linux if CMake cache goes stale

# Both stacks (repository root): combined line-coverage percentage
scripts/coverage.sh

# Regenerate FRB bindings after changing a module listed in rust_input (flutter_rust_bridge.yaml).
# When a module moves or goes away, delete its old files in lib/rust/ by hand.
cd crates/app_gui/flutter && flutter_rust_bridge_codegen generate
```

## Localization

The UI speaks Brazilian Portuguese and English, chosen from the OS language:
any Portuguese locale gets Portuguese, everything else gets English.
Translations live in `crates/app_gui/flutter/lib/l10n/app_<language>.arb`,
with `app_pt.arb` as the template. Presenters hand widgets enums and dates, and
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
  SAM, and the presenters, which tests build over use cases with fake gateways.
- There is no `support` folder or file. A helper lives in the test that uses it.

### Rust

- Follow the Rust API Guidelines, Clippy, `rustfmt` and the 2018+ module layout
  (no `mod.rs`).
- Expose only a crate's public API with `pub`. Everything else is `pub(crate)`
  or private.
- A gateway port trait ends in `Gateway`. Ports and implementations live one
  per file in the `gateways/` folders the Architecture section names, and the
  file names drop that suffix (`StudentRecordGateway` lives in `student_record.rs`,
  `StudentGatewaySamImpl` in `student_sam_impl.rs`).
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

### Presenters and bridges (`crates/app_gui/src/<feature>/`)

- A presenter (`adapters/*_presenter.rs`) holds all the presentation logic and
  emits ready-to-render states through a `StateStream`. It never imports FRB or
  `infrastructure/`.
- A bridge (`infrastructure/*_bridge.rs`) is what FRB exposes. Each method is one
  line that delegates to the presenter.
- What reaches SAM or the credential store is asynchronous, and no lock is held
  during a request. Filtering the roster is `#[frb(sync)]`, so keystrokes cannot
  overtake each other.
- Presenters run use cases through `reporting_panics`, so a panic becomes a
  failure state instead of leaving the screen loading.
- FRB scans only the modules `rust_input` lists in `flutter_rust_bridge.yaml`:
  states, DTOs, bridges, `Application` and startup. Never list a presenter.
- Send only what a screen uses.
- Presenter states are named `*State`, and the values they carry take a `Dto`
  suffix. Enums use struct variants (`Failure { report }`), never tuple variants.
- Text that depends on the language never crosses the bridge: send enums and
  `DateDto`. Widgets resolve them through `context.l10n` and the current locale.
- Errors cross as `ErrorReportDto { kind, details }`. Every error-to-report
  mapping is in `errors/adapters/error_report.rs`, except the startup one in
  `app/infrastructure/startup.rs`. `details` is the error source chain and
  must never contain credentials.

### Flutter

- Widgets only render the state and forward user events, with no decisions of
  their own (Humble Object).
- The login, roster, lessons and test request screens use the generated Rust
  types directly.
  `RustPresenter` holds the latest state, and widgets send events to its `rust`
  bridge. These features have only an `infrastructure/` layer, plus the Dart
  presenter of the location picker in `roster/adapters/` and the
  `DocumentOutletGateway` through which the test request is printed or shared,
  implemented over the `printing` package in `test_request/adapters/gateways/`.
- What never reaches Rust (settings, the location picker, the loading indicator,
  routing, window controls) keeps its presenters in `adapters/` and their
  gateways in `adapters/gateways/`, named as in Rust (`ChosenLanguageGateway`
  in `chosen_language.dart`).
- Flutter has no use cases, so it has no `use_cases/` folder. Its circles are
  Adapters and Infrastructure.
- Only startup calls Rust outside a presenter. It goes through `callRust`, which
  turns a thrown bridge error into the failure outcome.
- `test/` mirrors the feature and layer folders of `lib/`, but tests go
  through stable boundaries: presenters, screens and design-system widgets.
  Never write a test file for a widget or value private to one screen or
  presenter; test it through its owner, so a refactor breaks no test.
- Screen tests fake the bridge (`roster/fake_roster_bridge.dart`): they check
  that each state renders and each gesture sends its event. Which state follows
  an event is the Rust presenter's rule, tested in `crates/app_gui/tests/`.
- `rust_bridge_test.dart` loads the real library (Linux only). Never log in
  there: it talks to the real SAM.
- `integration_test/` starts the built app through `startSamBridge` over an
  empty data directory, so FRB loads the Rust library from where the platform
  bundles it and no remembered credential logs in to the real SAM. The
  Platforms workflow (`.github/workflows/platforms.yml`, run by hand) builds
  every release target, checks the library is bundled and runs this test on
  each desktop.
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
- Commit scopes in use: `auth`, `student`, `request`, `sam`, `gui`, `docs`,
  `tooling`
  (toolchains and dependencies).

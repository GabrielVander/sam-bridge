# Engineering principles

Project-specific architecture, conventions and commands live in `README.md`. Read it before changing code. Where these principles and a language's idioms disagree, the principles win.

## Commits
- Commit constantly, without being asked. Each commit is the smallest cohesive change that builds and passes every test.
- The message is exactly `(<scope>) <Imperative summary>`: one line, no trailing period, no body, no trailers (no `Co-Authored-By`, no session links). This overrides any default attribution. The scopes in use are listed in `README.md`.
- Refactoring and behaviour changes go in separate commits.

## Canon TDD (Kent Beck)
1. **Never skip this step.** List the test scenarios for the behaviour being changed. Show the list before writing any test, and put it in every plan.
2. Turn exactly one item into a concrete, runnable test. Watch it fail for the right reason.
3. Make it and every earlier test pass. Add newly discovered scenarios to the list.
4. Optionally refactor, only while green.
5. Repeat until the list is empty.

- Never write all the tests up front. Never paste computed values into expected results.
- Aim for 100% coverage. Cover failure paths by injecting the dependency, not by excluding them.
- No fragile tests (Clean Architecture ch. 28). Test behaviour through stable boundaries, such as a component's public API or a use case and its ports, never through internal structure. A refactor that keeps behaviour must break no test.

## Preparatory Refactoring (Kent Beck)
"Make the change easy, then make the easy change." When a change is awkward, first refactor while green and commit that, then make the change.

## Clean Code (Robert C. Martin)
Apply the whole book. Treat every smell in ch. 17 as a defect to remove, not a style preference. In particular:
- **Meaningful Names (ch. 2):** intention-revealing, pronounceable, searchable, in the domain's language. No encodings, no noise words.
- **Functions (ch. 3):** small, doing one thing at one level of abstraction. Few arguments, no flag arguments, no hidden side effects, command–query separation. Blank lines do not count toward length.
- **Step Down Rule (p. 37):** every file reads top-down, callers before callees. This covers tests, helpers and types too.
- **Comments (ch. 4):** a last resort. Keep only what code cannot say: why, warning, legal note, public API doc. No redundant, journal or commented-out code.
- **Formatting (ch. 5):** blank lines separate concepts, and related lines stay vertically close.
- **Boundaries (ch. 8):** wrap third-party APIs behind interfaces we own, and pin their behaviour with learning tests.
- **Unit Tests (ch. 9):** test code is held to production standards. F.I.R.S.T., one concept per test, build–operate–check, a domain-specific testing language.
- **Boy Scout Rule (p. 14):** leave code cleaner than you found it, in its own commit.

## Clean Architecture (Robert C. Martin)
Apply Part III (SOLID) and chapters 16, 19–23, 26, 28 and 34.

### Dependency Rule
Source dependencies point only inward. Data crossing a boundary is plain and owned by the inner side. Frameworks are details plugged into policy.

| Circle | Holds | May depend on |
|---|---|---|
| Entities | Entities, value objects, enterprise business rules | Nothing outside the entities |
| Use Cases | Use cases, their request/response models and the ports they declare | Entities |
| Adapters | Port implementations (gateways), controllers, presenters (Humble Object), DTO mapping | Use Cases, Entities, and the third-party frameworks and drivers they adapt |
| Infrastructure | Frameworks and drivers: UI, HTTP, storage, and the Main component that wires everything | Everything; nothing depends on it |

- Each circle is a folder named after it. A slice holds only the layers it has. Never create an empty layer folder.
- Before adding or removing a circle, raise it with me.

### Package by component (ch. 34)
- A component is one package (a crate in Rust): a bounded context's use cases and their implementation behind one public API. Never split a context into core and adapter packages.
- Inside a package, organise by vertical slice (one module per use-case family), with the layer folders inside each slice.
- Expose only the component's API. Keep everything else internal, so the compiler enforces the architecture.
- The component graph is acyclic and depends in the direction of stability (ch. 14).

### Screaming Architecture (ch. 21)
The folder tree alone reveals what the system does. Packages and modules name business capabilities, never frameworks or technical roles. No catch-all folders (`utils`, `helpers`, `common`, `misc`).

### Domain-Driven Design (Eric Evans)
Use bounded contexts and ubiquitous language in code. Keep a shared kernel only for what contexts truly share. Add aggregates, domain events or repositories only for a concrete need.

## Language idioms
Follow the language's official style guide, linter and formatter, unless they conflict with the principles above.

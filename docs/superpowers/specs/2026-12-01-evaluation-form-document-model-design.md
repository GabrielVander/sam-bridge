# Evaluation form as a positioned document model, rendered by krilla (design)

## Context

Today the evaluation form PDF comes from `lib_student`'s `EvaluationFormGatewayPdfImpl`. It loads
`crates/lib_student/assets/ficha_de_avaliacao.pdf` with `lopdf` and draws text over it at hand-measured
coordinates (`form_layout.rs`), with guessed font sizes (`AVERAGE_CAPITAL_WIDTH_IN_EMS`) and WinAnsi Type1
Helvetica, which turns anything outside Latin-1 into `?`.

**Why change:** Gabriel wants to **own the form itself**, as code that can be changed, not a template file.
**Hard requirement:** the generated PDF must be **visually indistinguishable** from the template.
**Decided:**
- An intermediate model of **positioned primitives** (text runs, lines, rectangles, images) describes each page
  exactly. A **krilla** adapter writes it as PDF. Other renderers (preview, SVG) can draw the same model later.
- Fonts are **metric-compatible clones** (OFL): Liberation Sans for Arial, Carlito for Calibri, Liberation
  Serif for Times New Roman (plus Liberation Sans Bold, which the template uses as is). Text positions and widths
  are identical, and only a few glyph shapes differ under zoom.

What the template is made of (`pdffonts`, `pdfimages`): Arial/Arial Bold, Calibri/Calibri Bold, Times/Times Bold
and Liberation Sans Bold subsets. A raster CCB logo (198×101). Frames and grey bands come from a full-page
transparent image plus about 2,000 vector path operations.

### Goals / non-goals / anti-goals
- Goal: every line, box, label and baseline sits where the template has it. The form's content and geometry are
  plain Rust data we own and can edit.
- Goal: values fit their boxes using real font metrics, and Unicode survives.
- Non-goal: a second renderer now. Filling more sections than today.
- Anti-goal: a form someone could tell apart from the template at normal viewing size. Krilla types leaking
  into entities.
- Constraint: Flutter, FRB DTOs and `GenerateEvaluationFormOutcomeDto` stay unchanged (still file name + PDF bytes).

### Approaches considered
- **Positioned primitives + krilla (chosen):** exact geometry, light dependency, can be compared point for point.
- Typst in process: its layout engine goes unused when everything has to be placed absolutely, and the dependency is heavy.
- Keep the template and overlay (today): rejected, because the form must be ours to change.

## Design

All in `crates/lib_student/src/evaluation_form/`. No new circle or crate.

**Entities**
- `form_document.rs`: the generic model, in points, origin top-left:
  `FormDocument { pages: Vec<FormPage> }`, `FormPage { width, height, elements: Vec<Element> }`,
  `Element::{Text { text, typeface, size, x, baseline, fit_width: Option<f32> }, Line { from, to, thickness },
  Rectangle { x, y, width, height, fill: Option<Gray>, stroke: Option<Stroke> }, Image { image, x, y, width, height }}`.
  `Typeface::{Arial, ArialBold, Calibri, CalibriBold, Times, TimesBold, LiberationSansBold}` names the template's
  faces, and the renderer maps each one to its clone. `FormImage::CcbLogo` is a name, and the renderer owns the bytes.
  `fit_width` asks the renderer to shrink text to fit, because only the renderer has font metrics. Add
  `Path` (cubic segments) only if a template shape needs it.
- `evaluation_form_composition.rs` + private submodules (`first_page`, `second_page`, one function per section,
  Step Down order). `compose(&EvaluationFormDetails) -> FormDocument` holds the pt-BR text, the measured
  geometry and the filled values. Instrument names move here from `form_layout.rs`, and `file_name_for` moves
  into the slice from the adapter.
- Geometry is **seeded once** from the template by a throwaway scratch script, not committed. It dumps text runs (font,
  size, position), lines and rectangles and decodes the full-page frame image into rectangles and lines. The values are
  transcribed as named constants in the section submodules.

**Use cases**
- The port is replaced by `EvaluationFormRenderer { fn render(&self, &FormDocument) -> Result<Vec<u8>, EvaluationFormRenderingError> }`
  (`UnableToRender { details }`). `EvaluationFormError::Rendering` wraps it, so the `api/error_report.rs` mapping keeps its kind.
- `GenerateEvaluationFormUseCase::execute` composes, renders and returns `EvaluationFormDocument { file_name, pdf_bytes }`.

**Adapters**: `adapters/gateways/evaluation_form_renderer_krilla_impl.rs` (+ private submodules)
- Maps elements to krilla surface calls: text with the clone font, shrunk to `fit_width` using the font's advance
  widths; strokes and fills; the PNG logo. Coordinates are top-left, as krilla uses.
- `EvaluationFormRendererKrillaImpl::bundled()` uses `include_bytes!` for `assets/fonts/*.ttf` (+ OFL licence files) and
  `assets/ccb_logo.png` (extracted from the template). `::new(fonts, logo)` takes injected bytes. Bytes that fail to
  parse give `UnableToRender`, which is how the failure path gets covered.
- Wired in `crates/app_gui/src/infrastructure/composition.rs` in place of `EvaluationFormGatewayPdfImpl::bundled()`.

**Test fixtures** (`crates/lib_student/tests/fixtures/`): the blank template moves here from `assets/`. Before the old
gateway is deleted, it renders a practical-only musician test and an MSA conclusion, and those two PDFs are committed as
fixtures for the appearance tests.

**Removed:** `evaluation_form_gateway_pdf_impl/` and `lopdf` as a runtime dependency. lopdf stays as a dev-dependency
(text extraction), and `hayro` (pure-Rust PDF rasteriser, same author as krilla) is added as a dev-dependency.

### Calls I made (check these)
- The model and composer are **entities**. The form's text and geometry *are* the rule being owned. README's "names
  live in the adapter" line gets updated.
- `Typeface` variants are named after the template's fonts, so the composer reads like the template, and the renderer
  owns the substitution.
- Appearance is guarded by **raster comparison tests per page region** against the fixtures. The pixel tolerance
  allows for the clone glyph differences, and the threshold and its reason are written next to it.
- krilla / hayro versions are pinned at implementation time (latest stable that builds on Rust 1.100.1).

## TDD scenario lists

Each item becomes one failing test at a time. Newly found scenarios get added as they come up.

**A. Learning tests** (`tests/krilla_learning.rs`, `tests/hayro_learning.rs`)
1. krilla writes a page of a given size whose text lopdf extracts.
2. Text drawn with an embedded TTF records that font's name in the PDF.
3. A filled rectangle rasterised by hayro shows its grey at its centre.
4. Unparseable font bytes are rejected (the failure seam the renderer relies on).

**B. krilla renderer** (`tests/evaluation_form_renderer.rs`, hand-built `FormDocument`s through `EvaluationFormRenderer`)
1. Each form page becomes a PDF page of that page's size.
2. A text is written at its position and size.
3. Each typeface is drawn with its clone font (Arial → LiberationSans, Calibri → Carlito, Times → LiberationSerif, bold variants).
4. A text within its `fit_width` keeps its size, and a wider one is shrunk until it fits, still whole.
5. Accented and non-Latin-1 characters survive (`Ç`, `É`, `Ł`).
6. A rectangle's fill and a line's stroke appear where placed (hayro pixel probe).
7. The CCB logo is drawn in its box.
8. Unparseable injected font bytes are reported as `UnableToRender`.

**C. Composition, through `GenerateEvaluationFormUseCase`** (`tests/generate_evaluation_form_use_case.rs`, a fake renderer captures the
`FormDocument`, read through a small test language such as `text_on(page)`, `value_under("Nome do Candidato")`)
1. The form has two A4 pages, and the first carries "FICHA DE AVALIAÇÃO DE CANDIDATO A MÚSICO".
2. Candidate name, congregation and municipality are written in capitals under their labels, fitted to their boxes.
3. The test date is written `dd/mm/yyyy` under "Data do Teste".
4. Every instrument is named in Portuguese (table test), and an unrecognised one is written as reported.
5. An organist or an MSA conclusion leaves the instrument blank.
6. The chosen test type gets an X between its parentheses, and the other four don't.
7. A practical-only test notes "(Somente Prática Instrumental)" after its label, and a full test doesn't.
8. An MSA conclusion marks no test type and writes "CONCLUSÃO MSA" in bold on the Oficialização row.
9. The method is written in capitals after "MÉTODO:" on page 2, and an MSA conclusion leaves it blank.
10. The file name is the capitalised name + " - FICHA DE AVALIAÇÃO.pdf", and illegal file-name characters become spaces.
11. A rendering failure surfaces as `EvaluationFormError::Rendering`.
12. (kept) Student not found, invalid test date, and student gateway failures behave as before.

**D. Appearance** (`tests/evaluation_form_appearance.rs`, real composer + krilla renderer, rasterised with hayro, compared
region by region with the fixtures at a fixed DPI, within the stated tolerance)
1. Page 1 header (logo, title, test-type list) matches the blank template.
2. Page 1 identification block (name, instrument, date, congregation, municipality, encarregado, consent band) matches.
3. Page 1 Teoria e Solfejo (Leitura Rítmica, Leitura Métrica with clefs, Hinos) matches.
4. Page 1 Prova Teórica box matches.
5. Page 2 Prática Instrumental (Escala, Método, Hinos, Postura/Afinação/Sonoridade) matches.
6. Page 2 Resultado Final and the four signature lines match.
7. A filled practical-only musician test matches the old gateway's fixture.
8. A filled MSA conclusion matches the old gateway's fixture.

## Commit sequence (each one green, formatted, clippy-clean)

1. `(docs) Add the evaluation form document model design`: `docs/superpowers/specs/2026-12-01-evaluation-form-document-model-design.md`.
2. `(student) Capture the template-rendered forms as test fixtures`: blank template copy + two filled PDFs from today's gateway.
3. `(tooling) Add krilla, and hayro for tests, with learning tests`: list A.
4. `(student) Render form documents with krilla`: model, port, adapter, fonts + licences, logo (list B, one commit per scenario or small group).
5. `(student) Compose the evaluation form as a document`: list C. The switch commit rewires `composition.rs` and deletes the old gateway, its
   tests and `assets/ficha_de_avaliacao.pdf`, and moves lopdf to dev-deps.
6. `(student) Draw <region> as the template does`: list D, one commit per region.
7. `(docs) Describe the krilla-rendered evaluation form`: README crate table (`lopdf` → `krilla`), plus the pt-BR text and
   geometry location.

## Verification
- `cargo fmt --all && cargo clippy --workspace --all-targets && cargo test --workspace`.
- `scripts/coverage.sh`: 100% of the new code, with the failure path covered by injected font bytes. If coverage reads exactly 50%
  after the removals, clear the stale `llvm-cov-target/debug/build` dirs.
- No change under `crates/app_gui/src/api/`, so no FRB regen. `flutter test` still passes.
- Manual side-by-side: `flutter run linux`, generate a practical-only musician test and an MSA conclusion, and open each
  next to the matching fixture at 100% and 200% zoom. Also `pdftoppm` both at 150 dpi and diff them with ImageMagick
  `compare` in the scratchpad. Show Gabriel the diff images.
- Mobile size check: `flutter build apk --release` before/after, and report the delta (fonts are about 1–2 MB).

# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Per-binding versions track the core crate's version. The repository ships
under a single coordinated tag (`vX.Y.Z`), driven by `.github/workflows/release.yml`.

## [Unreleased]

## [5.10.0] - 2026-12-23

### Changed

- **Faster missing-key reads on wide, sorted input (#93).** When the
  input's root object has 32 or more keys in byte-sorted order, a
  root-scope `var` whose key is absent now costs O(log n) instead of a
  full scan. The order is checked at most once per evaluation, on the 8th
  missed lookup, so rules with few misses don't pay for it. Results are
  the same for any key order; only the speed depends on it. The bindings
  parse JSON text in document order, so callers there (JS and Python
  included) benefit only if they serialize with sorted keys. Rust
  `serde_json::Value` input is sorted unless something in the build
  enables serde_json's `preserve_order` feature. Contributed by @aepfli.
- **The same for the other lookups (#93):** `missing`, `missing_some`,
  `exists`, and `var` / `val` with a computed or several-segment path. A
  computed path without dots is also looked up once instead of twice when
  its key is absent.
- **Dependency updates.** Every lockfile is refreshed. Python binding:
  pyo3 and pythonize 0.30. JVM: jackson-databind 2.23.1. UI: `@xyflow/react`
  12.12.1 (its bundled base styles are regenerated). The minimum versions of
  serde, serde_json and smallvec in the core crate are raised.
- **`chrono` and `chrono-tz` are gone (#96).** Datetime values, formats and
  arithmetic now live in `datavalue-rs` 0.4, which has no date dependency;
  time zones and the clock come from `jiff` with its bundled IANA table.
  Operators, error messages and `%` specifiers behave as before, except:
  - Zone rules are IANA 2026f instead of 2025b, so zones whose rules have
    changed since (`America/Vancouver`, for example) give new offsets.
  - Daylight saving time now continues after 2099. The old table ended
    there and kept one offset from then on.
  - The `CHRONO_TZ_TIMEZONE_FILTER` build variable no longer has an effect.
    The new table is smaller than the old one and is always complete.

  **Rust API:** `DataDateTime` no longer has a public `dt`, nor
  `DataDuration` a public `0`, which exposed chrono types. See
  [MIGRATION.md](MIGRATION.md#59--510-chrono-types-leave-the-rust-api).

### Fixed

- **A rule reused on other engines follows each engine's settings (#104).**
  A rule whose constants were folded at compile time is compiled again for
  an engine with other settings. That stopped after four distinct settings,
  and a custom truthiness closure could be mistaken for an earlier, dropped
  one. In both cases the rule returned a value folded under another
  engine's settings. The rule now keeps one compile per distinct setting,
  each custom closure counting as one, for as long as the rule lives.
- **Compile time no longer grows quadratically with the arms of an `if`.**
  A rule repeating one iterator expression in thousands of `if` arms took
  seconds to compile at a few megabytes.
- **Windows: `operators_json_test` handles CRLF line endings (#103).** Two
  tests compared `operators.json` and `overview.md` byte for byte, which
  failed on checkouts with `core.autocrlf=true`.

### Security

- **.NET: System.Text.Json 10.0.13 → 10.0.16** (#92), fixing
  GHSA-jhxf-6qff-p2jg and GHSA-mr7c-36pq-2g89 for `net8.0` consumers.
- **serde_json 1.0.157 or later is now required**, fixing RUSTSEC-2026-0649
  and the other serde_json advisories open against 1.0.154.
- **Unmaintained dependencies removed (#96):** `chrono`
  (RUSTSEC-2026-0543) and `chrono-tz` (RUSTSEC-2026-0555).

## [5.9.0] - 2026-10-22

### Added

- **Failure-inclusive metering (`Engine::evaluate_metered_report` and
  `Session::eval_metered_report`, #87).** Both return
  `Metered<Result<..>>` instead of `Result<Metered<..>>`, so `ops`
  is reported whether evaluation succeeds or stops with an error
  (`BudgetExceeded`, `Thrown`, and operator errors). Hosts enforcing a
  shared operation budget across multiple rules in one request can deduct
  the work a failing rule consumed before stopping. `Metered::transpose`
  converts `Metered<Result<T>>` into `Result<Metered<T>>`, and
  `evaluate_metered` / `eval_metered` remain unchanged.

### Fixed

- **Windows: `catalogue_gates_match_cargo_features` handles CRLF line
  endings (#86).** The test split `Cargo.toml` on `"\n["`, which missed
  section headers under `core.autocrlf=true` and swept dependency features
  into the `[features]` set. It now scans `.lines()`.

### Changed

- **Dependency updates.** Core crate: `datavalue-rs` 0.3.3. All workspace
  and binding lockfiles are refreshed, and install snippets in the book
  and the binding READMEs pin 5.9.0.

## [5.8.2] - 2026-10-18

5.8.2 changes no behaviour. It takes dependency updates.

### Changed

- **Dependency updates.** Core crate: `datavalue-rs` 0.3.2, `serde_json`
  1.0.154, `smallvec` 1.16.3; `proptest` 1.12 for the property tests. The
  root lockfile is refreshed, and the C, Node, Python and WASM lockfiles
  pick up the new core requirements.
- Install snippets in the book and the binding READMEs pin 5.8.2.

## [5.8.1] - 2026-10-08

5.8.1 changes no behaviour. It ships the JVM package that 5.8.0 could not
publish, and the documentation for the 5.8 API.

### Fixed (tooling)

- **The JVM binding publishes to Maven Central again.** GitHub's runner
  image moved from Maven 3.9.16 to 3.10.0 on 2026-10-04. Maven 3.10.0
  stages `maven-metadata-local.xml` beside the version directory,
  `central-publishing-maven-plugin` 0.11.0 leaves it in the bundle, and
  Maven Central rejected the 5.8.0 bundle ("Bundle has content that does
  NOT have a .pom file"), so `io.github.goplasmatic:datalogic` has no
  5.8.0. The release, the JVM build and CI's JVM tests now install Maven
  3.9.16, checksum-verified (`.github/actions/install-maven`). Every
  other package shipped 5.8.0.

### Changed (docs)

- The book, the crate README and every binding README describe the 5.8
  API: checking a rule before it runs (`check`, `compile_checked`), rule
  facts, the operator catalogue, `MissingVar`, operator families,
  per-compile templating modes, `SharedSession`, `Roots` and `ErrorCode`.
  A new Rule Analysis guide covers checking and inspecting rules. Examples
  use the APIs that replace the ones 5.8.0 deprecated, and install
  snippets pin 5.8.1.
- API doc comments now match the code: metered counts are the same under
  `MissingVar::Error`, the template key escape also applies through
  `compile_template`, `OperatorInfo::min_args` reports the declared
  minimum, Node and WASM list custom operator names in no particular
  order, `compileStrict` compiles an unknown operator (it fails at
  evaluation), the JVM, .NET and PHP builders describe strict operator
  names and families, and the C ABI points to
  `datalogic_session_evaluate_metered` for per-call limits.

## [5.8.0] - 2026-10-08

### Added

- **`Engine::operators()`** describes every built-in operator compiled
  into the build: canonical name and aliases, family and gating feature,
  the argument counts it reads (declared on every row whose body does not
  take any count, so `==` reports 2 or more and `map` exactly 2), whether
  it reads the data context, its effect
  (`pure`, `clock`, `throws`, `catches`), its cost class, and which
  argument (if any) runs under a pushed frame (`ScopedArg`). It is read
  from the same table that drives compilation and dispatch, so it cannot
  drift from what the engine does. New public types: `OperatorInfo`,
  `ScopedArg` (both `#[non_exhaustive]`).
- **`Logic::facts()`** reports what a compiled rule reads, which
  operators it uses, and whether its result is a function of its data,
  from one walk over the compiled tree. `reads()` lists the data paths
  read from the root as `DataPath` segment lists (sorted, with any path a
  shorter one covers dropped); reads inside iterator bodies and `try`
  catch arms resolve against the element or the error and are left out,
  while a level marker that climbs back to the root is kept.
  `has_computed_reads()` flags a path only known at runtime, and
  `reads_complete()` says whether `reads()` is everything the rule can
  read (no computed path, no custom operator). `operators()` lists
  canonical built-in names, matching `Engine::operators()`;
  `custom_operators()` the custom ones; `is_deterministic()` is false for
  `now` and any custom operator. The facts describe the rule after the
  optimizer, so a folded branch is neither read nor listed. A generated
  test checks every suite case: evaluating against data pruned to the
  reported reads gives the same outcome. New public types: `Facts`,
  `DataPath`.
- **`Roots`** evaluates several values as the fields of one top-level
  object without building it: `Roots::from([("data", &payload),
  ("metadata", &metadata)])` reads as `{"data": .., "metadata": ..}`.
  Each root is borrowed and viewed in place like a single input of its
  type (`&serde_json::Value`, `&OwnedDataValue`, `&ParsedData`,
  `&DataValue`, mixed freely), so a host no longer copies its parts into
  a combined value per evaluation. Accepted by every entry point that
  takes input, by reference or by value. Against a per-evaluation
  `json!` merge it measured 7 to 10 times faster for payloads of 4 to
  1,024 fields. A generated test splits every suite case's data into
  roots and checks the outcome is unchanged. New public types: `Roots`,
  `RootValue`.
- **`Engine::truthy_of`** applies the engine's configured truthiness to
  a value the host already holds: `&serde_json::Value`,
  `&OwnedDataValue`, `&ParsedData` or `&DataValue` (sealed
  `TruthyInput`). Hand-written checks on an evaluated result tend to
  differ from the engine: under the default rules an empty object is
  falsy, like an empty array, and a configured `TruthyEvaluator` applies.
  Tested against the engine's own `!!` for every representation and
  evaluator.
- **`Engine::check`** reports every problem the engine can see in a rule
  before it runs, in one pass, as `Diagnostic`s (a `DiagnosticCode`, a
  `Severity`, a message and an RFC 6901 JSON Pointer into the rule). Errors
  are what will fail: an object with several keys outside templating
  mode, an unknown operator (with a "did you mean" suggestion one edit
  away), `and` / `or` / `if` without an argument array, an argument count
  the operator rejects (read from the operator table, or from a custom
  operator's declared `CustomOperatorInfo`), and a literal timezone that
  does not exist. Warnings run but are probably mistakes: arguments an
  operator never evaluates, and in a template an output key one edit away
  from an operator name. `CheckMode` checks in the engine's mode, strictly
  or as a template. **`Engine::compile_checked`** compiles only a rule with
  no error diagnostic and otherwise returns a `CompileError` listing them
  all. A generated test checks that `compile` fails exactly when `check`
  reports a compile-level problem. Run over the 525 rules stored in Orion
  and dataflow-rs, it reports nothing in the mode they are compiled in. New
  public types: `CheckMode`, `Diagnostic`, `DiagnosticCode`, `Severity`,
  `CompileError`.
- **`EvaluationConfig::missing_var`** chooses what a `var` / `val` read that
  finds nothing evaluates to: `MissingVar::Null` (the default, JSONLogic's
  rule) or `MissingVar::Error`, which raises `VariableNotFound` naming the
  path, so a typo in a path fails instead of flowing on as `null`. A
  default (`{"var": ["x", 0]}`), a present `null`, `missing`,
  `missing_some`, `exists` and iteration metadata are not misses, and
  `try` catches the error. The iterator fast paths that read fields
  inline step aside in error mode so every read raises the same way. Also
  settable from the bindings' JSON config as `"missing_var": "error"`. New
  public type: `MissingVar`.
- **`SharedSession`**, a `Session` that holds its engine by `Arc`, so it
  is `'static + Send`: it can be a struct field, move to another thread or
  live across an `.await` without borrowing the engine
  (`SharedSession::new(Arc<Engine>)` or `From<Arc<Engine>>`). It is
  `Session<'static, Arc<Engine>>`: `Session` gained a defaulted type
  parameter for how it holds the engine, so `Session<'_>` still names the
  borrowed form and both have the same methods. `Session::engine()` returns
  the engine either way. A host that kept a thread-local arena because a
  session borrowed the engine can keep a session per worker instead.
- **`Error::code()`** returns an `ErrorCode`, the error's kind without its
  payload: one variant per `ErrorKind` variant, `Copy`, `Eq`, `Hash`,
  present in every build. `ErrorCode::as_str()` is the name `Error::tag()`
  has always returned (`tag()` is now defined through it), it parses back
  with `FromStr`, and `ErrorCode::ALL` lists every code, so a host can
  switch on the kind instead of comparing tag strings. `ErrorKind::code()`
  gives the same for a bare kind. New public types: `ErrorCode`,
  `UnknownErrorCode`.
- **`EngineBuilder::try_add_operator`** refuses a name that a built-in
  operator of the build answers to (aliases included), where the custom
  operator would never run, with a `ConfigurationError` naming the
  built-in. `add_operator` is unchanged. `EngineBuilder::check_operator_name`
  gives the same refusal without consuming the builder, which the C ABI's
  strict-names registration uses, so it follows the builder's families too.
  **`EngineBuilder::try_build`** checks every name `try_add_operator`
  took against the builder's final families (`Engine::to_builder()`
  carries them over), and refuses a `max_recursion_depth` of 0, as
  `EvaluationConfig::from_json_str` does; `build()` is unchanged.
- **`Engine::compile_template` and `Engine::compile_strict`** choose
  the templating mode for one compile instead of for the engine. The
  engine's custom operators, template key escape and folding setting
  still apply, so one engine can check a condition strictly and compile
  an output template, where a host used to build an engine per mode and
  keep their operator registrations in step. A generated test checks
  every suite case: each mode gives the same compiled rule and outcome as
  an engine built in that mode.
- **`CustomOperator::check`** lets a custom operator validate a call's
  arguments as written, before anything runs. `Engine::check` and
  `compile_checked` call it for each call whose argument count fits the
  operator's declaration; `compile` does not. It returns
  `Diagnostic::error` or `Diagnostic::warning`, optionally narrowed with
  `at_argument(i)`, and the checker fills in the JSON Pointer and the
  operator name, under the new code `DiagnosticCode::OperatorCheck`. The
  default accepts every call. `Box<dyn CustomOperator>` and `Arc<T>`
  forward it.
- **Operator families at runtime.** `EngineBuilder::with_families(..)`
  keeps an engine to the JSONLogic core plus the families it names
  (`Family::ExtString`, `Family::DateTime`, ...), whatever this build
  compiled in; by default an engine has every compiled family, as before.
  A family left out is not there for that engine: its names compile as
  unknown operators (an error at evaluation, or from `compile_checked`
  and `check`), as output fields in templating mode, or as a custom
  operator registered under that name. `Engine::operators()`,
  `builtin_operator_names()`, `check`'s suggestions and
  `try_add_operator` follow the engine's families. The set applies at
  compile time: a rule compiled on another engine keeps its operators.
  New public type: `Family` (`#[non_exhaustive]`, every family named in
  every build, with `Family::ALL`, `name()` and `is_compiled()`). This is
  the 5.x step towards turning the `ext-*` features into runtime
  families in 6.0.
- **Trace node pointers.** `TracedSession::compile(rule)` compiles a rule
  the way the one-shot trace does (no folding) and records, for every node
  id, the RFC 6901 JSON Pointer of the rule value that node was compiled
  from. `Logic::pointer(id)` and `Logic::pointers()` read them back, so a
  debugger places each `ExpressionNode` and `ExecutionStep` in the rule as
  written (`"/if/1"`, `"/!"` for a lone argument, the key as written for an
  alias such as `?:`) instead of re-deriving the compiler's canonical forms.
  An ordinary compile records none.
- **`Logic::compiled_on(&engine)`** tells whether that engine instance
  compiled the rule (not one built alike or rebuilt from it). Any engine
  can still evaluate any rule; in 6.0 a rule evaluates only on its own
  engine, so a host can use this to find the places that rely on the
  name lookup now.
- **`Engine::to_builder()`** starts a builder from a running engine: the
  same custom operators, config, templating mode, template key escape and
  folding setting. Both engines share each operator instance, so a host
  that rebuilds on every reload changes only what differs instead of
  registering every operator again. The engine now stores its operators
  as `Arc<dyn CustomOperator>`.
- **`CustomOperator::info`** lets a custom operator declare what the
  engine may assume about it, as a `CustomOperatorInfo`: whether it is
  deterministic, whether it reads the data context, and how many arguments
  it takes. The default method returns `CustomOperatorInfo::opaque()`
  (nondeterministic, may read the context, any count), so existing
  operators are unchanged. A deterministic operator that does not read the
  context, called with constant arguments, is evaluated once at compile
  time and folded like a built-in. `Logic::facts()` trusts the declaration
  (`is_deterministic()`, `reads_complete()`), and a declared argument count
  is checked before any argument runs. `Engine::custom_operator_info(name)`
  reads it back. `Box<dyn CustomOperator>` and `Arc<T>` forward it.
- **`Arc<T>` implements `CustomOperator`** (for any
  `T: CustomOperator + ?Sized`, `Arc<dyn CustomOperator>` included), so
  one operator instance and its state can be registered on several
  engines, for example on every engine a host builds on hot reload,
  without a wrapper type.
- **`all-operators` feature** enables every operator family. The
  bindings and the benchmark now depend on it instead of listing the
  families one by one.
- **`docs/src/operators/operators.json`**, a machine-readable operator
  catalogue rendered from the table and checked by a snapshot test. The
  feature table in the operators overview is generated from the same
  table, and the React editor's registry test checks its picker entries
  and argument counts against the catalogue.

### Added (bindings)

- **The 5.8 API in every binding.** WASM, Node, Python, Go, JVM, .NET and
  PHP gain the per-compile templating mode (`compileTemplate` /
  `compileStrict`), `compileChecked` (failing with error type
  `CompileError` and its diagnostics), `check` with a mode, the operator
  catalogue (`operators`, the schema of `docs/src/operators/operators.json`),
  rule facts (`Rule.facts`), the engine's `truthy`, and an option that
  refuses a custom operator named like a built-in (`strictOperatorNames`
  and its per-language spellings). Errors also carry their node-id
  breadcrumb. Python gains `template_key_escape`, which the other bindings
  already had. `truthy` reads a string as JSON text in every binding
  (`truthy("[]")` is `false`), and no binding reads a metered budget of
  `0` as a budget nothing fits in: it is the engine's own budget across
  the C ABI and refused where the budget can be left out (Python,
  JavaScript). .NET takes an escape outside the BMP (`Rune` or `string`).
- **C ABI v2, minor 1.** New entry points: `datalogic_engine_compile_mode`,
  `datalogic_engine_compile_checked`, `datalogic_engine_check`,
  `datalogic_engine_operators`, `datalogic_engine_truthy`,
  `datalogic_rule_facts`, `datalogic_session_evaluate_metered`,
  `datalogic_engine_builder_set_template_key_escape`,
  `datalogic_engine_builder_set_strict_operator_names`,
  `datalogic_error_diagnostics_json`, `datalogic_error_node_ids_json`,
  `datalogic_traced_session_evaluate_mode` and `datalogic_abi_minor()`. Existing symbols are unchanged, so v2 wrappers
  keep working; a wrapper that calls the new ones checks
  `datalogic_abi_minor() >= 1` at load. The mode enum is exported as
  `datalogic_mode`.
- **`evaluateInt` / `evaluateFloat` in Node and WASM**, the typed-result
  names the other bindings use. `evaluateNumber` is deprecated.
- **One JSON wire format per document.** The bindings share
  `crates/datalogic-bind` (not published), which defines the traced-run,
  catalogue, facts and diagnostics JSON and the custom-operator bridge,
  replacing four copies of the trace serialiser and the type-name helper.
- **Operator families in every binding**: `families` (Node, WASM,
  Python), `Families` (Go), `withFamilies` (JVM, PHP), `WithFamilies`
  (.NET), over the new C entry point
  `datalogic_engine_builder_set_families` (a JSON array of family names).
  An unknown family name is a `ConfigurationError`; five scenarios check
  the option in all eight bindings.
- **Traced runs carry `pointers`.** Every binding's `evaluateWithTrace`
  envelope (`datalogic_bind::traced_json`) adds `pointers`, mapping each
  node id to the JSON Pointer of the rule value it was compiled from; the
  JVM, .NET and PHP `TracedRun` models expose it (`pointers()`,
  `Pointers`, `$pointers`). It is absent when the rule does not compile.
  `schemas/trace.v1.json` lists it, and two scenarios check it in all eight
  bindings. Each binding's traced evaluation also takes a compile mode
  (`"template"` / `"strict"`, or its `CompileMode`), as
  `TracedSession::with_mode` does in Rust, so a rule compiled with
  `compileTemplate` can be traced; a scenario checks it in all eight.
- **A scenario suite every binding runs** (`bindings/scenarios/api.json`),
  and a test that keeps PHP's FFI header and the JVM and .NET native
  declarations in step with the generated `datalogic.h`.

- **Versioned wire schemas** (`schemas/*.v1.json`, JSON Schema 2020-12)
  for the traced-run envelope, serialised errors, the operator catalogue,
  rule facts and check diagnostics. `datalogic-bind`'s tests validate real
  output against them and reject unlisted properties, so a format change
  is a reviewed schema change.

### Fixed (UI)

- **The debugger places trace steps by the engine's pointers.** It matched
  each trace node to the rule by re-implementing the compiler's canonical
  forms (alias folding, `var` / `val` normalisation, single-argument
  unwrapping) and fell back to loose and positional guesses, so a compiler
  change could attach steps to the wrong node without any error. It now resolves each
  node's pointer against the rule it shows and pairs operands by identity;
  `child-matching.ts` and its heuristics are gone, and a step no node
  claims goes to the nearest placed node whose pointer strictly encloses it.
  A trace without pointers, or converted without the rule as written, pairs
  operands with children by their expression text, then by position.
- **Adding a case to a `switch` in the editor works again.** The editor
  compared the operator's argument limit (3) against the node's cells (a
  `switch` with one case has four), so "add case" did nothing once the
  catalogue gave `switch` its real limit, and the context menu and
  properties panel hid it. Every add action now asks one check
  (`canAddArgument`), which lets the case, else-if and path-segment editors
  grow a node past the limit, since they grow one argument rather than
  adding one.
- The UI no longer carries a stale `@goplasmatic/datalogic-wasm` 5.4.0
  devDependency; every build already resolved the package to the WASM built
  from this tree. A build-time type check keeps the editor's hand-written
  WASM interface in step with the generated typings.
- **The CommonJS build (`require`) starts the WASM engine again**; Jest,
  CJS SSR and older-bundler consumers got an editor without evaluation.
  The editor shows a banner when the engine fails to load.
- **Keyboard shortcuts apply only while focus is inside that editor**,
  instead of taking keys from the host page and driving every editor on
  it.
- **The selection, open properties panel, pan and zoom survive the
  `onChange` round trip** in a controlled editor; they reset ~300 ms after
  each edit. Two editors on a page keep their properties-panel labels and
  focus to themselves.
- **The bundled React Flow styles and the editor's handle and edge
  overrides no longer restyle other React Flow canvases** on the page, and
  touch panning gets upstream's `touch-action: none` back.
- **Debugger stepping re-renders only the nodes that change**, and long
  traces no longer slow playback quadratically. Inline `config` /
  `customOperators` objects no longer make the editor re-check its inputs
  every render.
- `uuid`, `lucide-react` and `@dagrejs/dagre` are no longer installed as
  dependencies (they were always bundled), and `dist` no longer carries
  dangling `sourceMappingURL` comments.

### Deprecated

- The WASM `CompiledRule` class and the free `evaluate(logic, data,
  templating)` and `evaluateWithTrace(logic, data, templating)` functions:
  build an `Engine` and use its `compile`, `evalStr` and
  `evaluateWithTrace`. `evaluateNumber` in Node and WASM: use
  `evaluateFloat`. All are removed in 6.0.

### Changed

- **A custom operator call no longer looks its operator up by name.** The
  compiler records the operator's slot on the engine that compiled the
  rule, and dispatch indexes that slot; a rule evaluated on another
  engine still finds that engine's operator by name, as before. A rule
  calling eight custom operators measured 181 ns per evaluation before and
  75 ns after.
- **`ErrorKind::BudgetExceeded` exists in every build.** The variant
  was compiled in only with the `budget` feature, so code outside
  datalogic had to match on `Error::tag() == "BudgetExceeded"`. It is now
  always present (`ErrorKind` is `#[non_exhaustive]`, so this is
  additive); only the `budget` feature raises it.
- **One declarative operator table.** Every built-in operator is now one
  row in `operators/table.rs` plus one function. The `OpCode` enum, name
  lookup, dispatch arms, `builtin_operator_names()`, and the constant
  folding, CSE and scope classifications are generated from the row or
  derived from the facts it declares, replacing six hand-maintained
  classifier lists. Fixed-arity operators (the string, object, datetime,
  math, tensor and flagd `sem_ver` families, plus `!`, `!!`, `in`,
  `substr`, `type`, `length`) are plain typed functions whose argument counting, evaluation
  and result conversion are generated. Every `InvalidArguments` message
  is unchanged, all suites pass on every compile path, and the canonical
  benchmark is within noise.
- **Editor argument counts for `!=`, `!==`, `switch` and `match`.** The
  React editor offered `!=` and `!==` as chainable, but the engine
  compares only the first two operands and ignores the rest; they are now
  two-operand nodes. `switch` / `match` accept at most a value, the case
  list and a default, as the engine reads. Found by the registry test
  against the catalogue's new argument counts.
- **Nested `!` / `!!` always collapse to one operator.** The optimizer
  already rewrote `!(!x)` to `!!x` and `!!(!!x)` to `!!x`; it now also
  rewrites `!(!!x)` and `!!(!x)` to `!x`, except under a custom truthy
  evaluator (see Fixed). Results are unchanged; a rule with that shape
  shows the shorter form in `Logic::to_json()` and in traces.
- **Tensor error precedence.** When a tensor operator call has two
  problems, a different one may now be reported: a missing argument is
  reported before any argument is evaluated, and an error raised while
  evaluating a later argument now wins over a coercion error on an
  earlier one. Calls that succeed are unaffected.
- **`sort` with a literal key expression is no longer constant-folded.**
  Its key runs per element, like every other iterator body, and is now
  classified that way. Results are unchanged; the engine evaluates the
  rule at run time.

### Fixed

- **Constant folding no longer changes what a rule means.** A few
  operators read whether an argument is written as a literal: a single
  literal array is an error for `+`, `*`, `max` and `min` but a computed
  one is summed or scanned; `sort` rejects a literal `null` source but
  returns `null` for a computed one; a literal `var` / `val` path is split
  differently from a computed one; `switch` reads only a literal case
  table. Folding turned an expression with no data reads into a literal
  first, so `{"+": [{"if": [true, [1, 2], 0]}]}` was `NaN` on the default
  engine and `3` with folding off or in a trace, and
  `{"var": {"cat": ["a", ".b"]}}` read `a` then `b` instead of the key
  `"a.b"`. Those positions are now declared in the operator table
  (`literal_args`) and an expression there keeps its own node; everything
  inside it still folds. `Logic::facts()` follows: a path computed from
  literals is reported as computed.
- **`sort` by a field reads a missing field as `null`.** With a plain
  `{"var": ..}` key, an element without the field sorted before one whose
  field is `null`; with any other key expression they tied and kept their
  input order. They now tie on both paths.
- **A fractional `slice` bound is an error whether written or computed.**
  The engine ignored a literal `1.5` while a computed one raised `NaN`;
  both raise `NaN` now. Whole floats (`2.0`) are still indices.
- **A fractional `missing_some` minimum rounds up.** `2.5` means at least 3
  present, as JSONLogic's `present >= need` reads it. A literal minimum was
  truncated and a computed one fell back to 1.

A new reference interpreter in the test suite (`tests/oracle/`) found
these. It evaluates rules without any optimization, and the tests compare
it with the engine on every suite case and on generated rules.

- **`filter` with a strict comparison against `null` now sees missing
  fields.** `{"filter": [list, {"===": [{"var": "v"}, null]}]}` dropped the
  items that have no `v` field (and `!==` kept them), although a missing
  field reads as `null` everywhere else. Only `filter`'s
  field-against-literal fast path was affected; `all` / `some` / `none`
  and traced evaluation were already right.

- **`map` arithmetic stays exact next to an overflowing element.** A
  `map` whose body is `+`, `-` or `*` on a field and a literal, or on two
  fields, computed the whole array in `f64` as soon as one element
  overflowed `i64`, rounding exact neighbours past 2^53:
  `{"map": [list, {"+": [{"var": "x"}, {"var": "y"}]}]}` turned
  `i64::MIN + 3` into `i64::MIN`, and `{"-": [{"var": ""}, i64::MAX]}`
  returned `i64::MIN` for every element. Each element is now computed
  exactly as the arithmetic operators compute it. This also affected
  `reduce` over such a `map` when the fold could not be fused (for
  example with a non-number initial value).

- **Partial constant folding of `+` and `*` gives what evaluation gives.**
  The static arguments of a call with dynamic ones were regrouped and
  folded together, but integer overflow into `f64`, `f64` rounding and
  numeric-string coercion do not regroup:
  `{"*": [0.1, {"var": "x"}, 10]}` was `3` folded and
  `3.0000000000000004` with folding off. Only a leading run of integer
  literals that folds exactly is folded now, and only while three or more
  arguments remain, since the two-argument forms coerce differently.
- **Iterator predicates compare as `==`, `===` and `in` do.** The
  `filter` / `all` / `some` / `none` fast paths compared integers exactly
  under `===` (the operator compares numbers as `f64`) and compared two
  strings byte for byte, without the `datetime` feature's check for two
  spellings of one instant. `{"filter": [xs, {"===": [{"var": "k"},
  9007199254740992]}]}` over `k = 9007199254740993` returned `[]` though
  the bare `===` is true, and `"2024-01-01T00:00:00Z"` did not match
  `"2024-01-01T00:00:00+00:00"` inside an iterator. A comparison that
  needs the datetime check now runs on the general path.
- **Nested `!` / `!!` keep their meaning under a custom truthy
  evaluator.** Folding collapsed `{"!": [{"!": [x]}]}` into `{"!!": [x]}`
  (and, new in this release, the other nested forms), which assumes a
  boolean's truthiness is itself; a `TruthyEvaluator::Custom` need not
  agree. The collapse is skipped under a custom evaluator, as the CSE
  pass already was.
- **A computed timezone fails the same way folded or not.** Folding
  turned `{"cat": ["Nowhere/", "Zone"]}` in `format_date` / `parse_date`
  into a literal, which the compile-time zone check rejected with a bare
  `InvalidArguments`; unfolded it was `Unknown timezone: Nowhere/Zone`.
  The zone position is declared `literal_args`.
- **Traced `sort` by a field records each key.** The keys were read on a
  fast path, so the trace showed no step for them.
- **Error-path pointers escape like trace pointers.** `PathStep`'s
  `json_pointer` did not escape `/` and `~` in an operator name (`/~1/0`
  under `/`), and for a rule compiled for tracing it is now that rule's
  recorded pointer.
- **A huge `missing_some` minimum stays huge on 32-bit targets.** On
  wasm32 a minimum past `u32::MAX` wrapped to a small one.
- **`Logic::to_json()` reads back as the rule.** A call with one argument
  was written with the argument in place, so an argument that is an
  array read back as the argument list (`{"max": [[1, 2]]}` became
  `{"max": [1, 2]}`), and `and` / `or` / `if`, which take only an array,
  read back as an error (`{"or": [0]}` became `{"or": 0}`). Both now keep
  the array. Literal-shape arguments staying unfolded in this release made
  the shapes reachable on the default engine.
- **A `reduce` can no longer build a value deep enough to abort the
  process.** A fold that wraps its accumulator each step
  (`{"reduce": [xs, [{"var": "accumulator"}], null]}`) nested one level per
  item, and serialising, comparing or copying the result recursed once per
  level: 100,000 items overflowed an 8 MiB stack and aborted with
  `fatal runtime error: stack overflow`, which no `catch_unwind` can stop.
  The accumulator may now nest at most 1,024 levels (four times what the
  parser accepts as input), and passing that is an `InvalidArguments`
  error. Accumulators are measured against the previous step's parts and,
  for bodies of built-ins, only every few steps, so folds to numbers and
  folds that rebuild flat lists cost what they did.
- **`format_date` with an unknown chrono specifier is an error, not a
  panic.** A raw specifier chrono does not know (`"%Q"`) or a trailing `%`
  panicked inside chrono's formatter. It is now
  `InvalidArguments("Invalid date format")`.
- **A rule compiled on one engine follows the evaluating engine's
  settings.** Constant folding evaluates under the compiling engine's
  number coercion, NaN and division handling, loose equality and
  truthiness, so `{"/": [1.5, 0]}` compiled on a default engine kept
  `1.797e308` on an engine set to return `null` on division by zero, while
  the same division computed at runtime returned `null`; a dead `if` branch
  was dropped by the compiling engine's truthiness. A rule whose compile
  folded something under those settings now keeps its source and is
  compiled again on an engine whose settings differ (once per distinct
  setting, cached on the rule). Rules evaluated on the engine that
  compiled them, or on one with the same settings, are unchanged.
- **A record with a `datetime` or `timestamp` field is ordinary data.**
  Any object carrying such a key was taken for the boundary form of a
  datetime, so `===` and `==` judged two different records equal by that
  field alone, `in` matched them, `distinct` dropped all but one, and
  `type` reported `"datetime"` or `"duration"`. Only the single-key form
  (`{"datetime": "..."}`, `{"timestamp": "..."}`) is a datetime now.
- **`Logic::to_json` writes valid JSON and keeps dotted `val` keys.**
  Paths, `missing` / `exists` paths, template keys, custom operator names
  and `throw` types holding quotes, backslashes or control characters
  came out unescaped (so the trace tree's `expression` strings broke
  too), and `{"val": "a.b"}` came back as `{"var": "a.b"}`, which reads
  `a` then `b`. Such reads are now written in the `val` form; other output
  is unchanged.
- **`Error::resolve_path` names a `var` default and template fields
  right** on a rule not compiled for tracing: `/var/1` (was `/var/0`) and
  `/b` (was `/1`), as a traced compile records them.
- **`Error::operator` names the innermost failing operator**, custom
  operators included, and plain and traced runs agree. It was the root
  operator unless a deeper site set one, and the traced run always
  reported the root. *Behaviour change* in that field and in the
  serialized error's `"operator"`.
- **`fractional` weights past 32 bits no longer overflow.** `[i64::MAX,
  1]` returned null and `[2^40, 2^40]` split differently from `[1, 1]` in
  release builds (a debug build panicked). Weights clamp to `i32::MAX`, as
  flagd's are 32-bit; weights within 32 bits pick exactly as before.
- **Tensor constructors refuse more than 2^28 elements.** `zeros`, `full`,
  `scatter`, `rle_expand`, `one_hot` and `pad` sized a buffer from the
  rule's dimensions with only a `usize` overflow check, so
  `{"zeros": [[1000000, 1000000], "f64"]}` asked for 8 TB and hung or
  aborted the process. Past 2^28 elements (2 GiB of `f64`) they are now
  `InvalidArguments`.
- **Metered counts no longer depend on data types, tracing or
  `MissingVar`.** Iterator fast paths now charge what the general path
  charges for the same data, and the double charge when a fused
  `reduce(map(...))` gave up is gone. *Behaviour change:* counts for
  fast-path shapes rise to match the general path.
- **The `reduce` fast path no longer treats `accumulator.x` as the whole
  accumulator** (`{"+": [{"var": "current"}, {"var": "accumulator.x"}]}`
  summed the accumulator itself).
- **Datetime arithmetic takes any number of operands, in either order:**
  `{"+": [dt, "1d", "1d"]}`, `{"+": ["1d", dt]}` and `{"-": [dt, "1d",
  "1d"]}` raised NaN.
- **Integers above 2^53 compare, divide and sort exactly** in `==` (with
  integer strings), `===`, `<` and friends, `/`, `%` and `sort`, and
  variadic `+` / `*` coerce numeric strings as the binary forms do.
  *Behaviour change:* such values are no longer rounded or judged equal.
- **`NanHandling::CoerceToZero` substitutes 0** as documented instead of
  skipping the value: `{"*": [2, "x", 3]}` is `0`, not `6`.
- **The strings `"NaN"`, `"inf"`, `"infinity"` and overflowing literals no
  longer coerce to non-finite numbers.** Arithmetic applies NaN handling
  to them (it produced `null`), `==` and `<` raise NaN, and `abs`, `ceil`
  and `floor` raise `InvalidArguments`.
- **`ceil` / `floor` keep results outside the `i64` range as floats**
  instead of saturating to `i64::MAX` / `i64::MIN`.
- **`lower` / `upper` apply context-sensitive Unicode case rules**
  (`"ΟΔΟΣ"` → `"οδος"`).
- **`type` classifies strings with the datetime and duration parsers:**
  `"password1"` is `"string"` (it was `"duration"`), and an offset or
  naive ISO datetime is `"datetime"`.

### Fixed (bindings)

- **Node: `@goplasmatic/datalogic-node` ships its `index.js` loader and
  `index.d.ts` typings again.** 5.1.1 through 5.7.1 published the
  package with only `package.json`, the README and the LICENSE, so
  `require('@goplasmatic/datalogic-node')` failed with
  `MODULE_NOT_FOUND` (the per-platform packages were complete). The
  release now hands the generated loader to the publish job, and refuses
  to publish the package without it.
- **Node: a panic in the engine throws instead of aborting Node.** No
  export was guarded, so any panic killed the process (and a panic in
  `evaluateStrAsync` ran unguarded on the libuv pool). Every export now
  carries `#[napi(catch_unwind)]`, and every call into the engine turns a
  panic into a thrown error (or a rejected promise) with
  `name`/`errorType` `"InternalError"`.
- **Go: custom operators keep working after the Engine is closed or
  collected.** `Engine.Close()` (also its finalizer) deleted the callback
  handles that Rules and Sessions from that engine still call, so a later
  evaluation crashed the process with `misuse of an invalid Handle`. The
  handles now belong to a registry that the Engine, every Rule, Session
  and TracedSession keep alive, and the callback state passes through C as
  a C-allocated box rather than a Go pointer, as cgo's pointer rules
  require.
- **.NET: custom operators keep working after the Engine is disposed or
  finalized.** `Engine.Dispose()` freed the delegates' `GCHandle`s while
  Rules and Sessions still called them, failing with
  `operator handle had wrong type`. The handles now belong to an object
  that the Engine, every Rule, Session and TracedSession hold.
- **C ABI: a custom-operator callback that re-enters the session running
  it gets `DATALOGIC_STATUS_INVALID_ARG`** instead of undefined behaviour
  (memory corruption in Go, JVM, .NET and PHP); `reset` / `free` on that
  session do nothing, and `allocated_bytes` returns 0.
- **C ABI: builder setters called after `datalogic_engine_builder_build`
  fail with `DATALOGIC_STATUS_INVALID_ARG`** (`set_config_json`,
  `set_families`, `set_template_key_escape`, `add_operator`); they
  returned OK and did nothing.
- **Traced evaluation keeps the result's object key order** in every
  binding; keys came back sorted.
- **Node: `allocatedBytes` no longer wraps above 4 GiB.** Python releases
  the GIL while compiling and checking. A typed-result mismatch on a
  datetime or duration reports `got string`, not `got object`.
- **Go, .NET, PHP, JVM: an engine builder dropped before `Build` no longer
  leaks its native builder**, and Go, .NET and JVM `Close` / `Dispose` /
  `close()` free a handle exactly once under concurrent calls. JVM handles
  never closed are freed by a shared `Cleaner`.
- **PHP: Rules, Sessions and TracedSessions keep their Engine (and its
  custom operators) alive**, wrapping a native handle a second time throws
  `InvalidArgumentException` instead of double-freeing it later
  (*behaviour change*), and the native library is found on Windows (the
  machine name was matched case-sensitively against `AMD64` / `ARM64`).
- **Go, .NET (and JVM for non-string fields): a malformed batch item
  decodes like the other hosts**, as tag `"InternalError"` with the raw
  JSON as the message.
- **JVM: the native library is extracted once to a per-user cache named by
  its SHA-256** (`~/.cache/datalogic/native/` or the platform
  equivalent, falling back to a temp directory) instead of a fresh temp
  directory per start, which piled up on Windows. The jar declares
  `Automatic-Module-Name: com.goplasmatic.datalogic`.
- **Go: the module tag's static libraries are about 6x smaller**
  (darwin/arm64 81.6 → 13.5 MB): a debuginfo-free, LTO'd `go-release`
  profile. **.NET** ships `net8.0` and `net10.0` builds.
- **WASM: the npm package declares `engines.node >=18`**, matching the
  Node package. Python wheels list Python 3.14.

### Performance

- **Evaluating against an owned, serde or `Roots` input brings in only
  what the rule reads.** A compiled rule whose reads are all known
  (`Logic::facts()`, `reads_complete()`) and that does not read the whole
  input now views only those paths: on the way down each path only the
  object keys it names, and the whole value at its end. Reading one field
  of an 8 MB context through `Engine::evaluate` or a `Session` takes 36 ns
  owned and 41 ns serde, where viewing the whole input took 2.96 ms and
  15.7 ms; a 1 KB context is 3 to 12 times faster. `Roots` keeps only the
  roots a rule reads. Results are unchanged: every suite case gives the
  same outcome projected and whole, under default, unfolded and
  `MissingVar::Error` engines. A rule with a computed path, a custom
  operator that reads the context, or a read of the whole input is viewed
  whole as before, as is a rule evaluated on an engine other than the one
  that compiled it, and traced runs. JSON text and `ParsedData` inputs
  are unaffected. `tools/benchmark` gains a `projection` binary for these
  numbers.
- **`filter`, `all`, `some` and `none` over a comparison predicate are
  faster and no longer layout-sensitive.** The recognised predicate shape
  is now dispatched once per call instead of once per item. Over 1,000
  items: `{">": [{"var": ""}, 500]}` filters in 1.17 µs (was 3.2 µs, or
  6.0 µs in some builds of the same code), full `all` / `some` scans are
  3.7 to 3.9 times faster, and comparisons on a field are 26 to 31% faster.
- **`map` and `reduce` arithmetic fast paths fix their operation outside
  the loop.** Over 1,000 items: `reduce` with `{"+": [{"var":
  "current.score"}, {"var": "accumulator"}]}` is 21% faster, a fused
  `reduce` over `map` 9 to 16%, `map` with two fields 13% and with a
  fractional literal 38%; the remaining shapes are flat to 5% faster. The
  timings are now the same across builds of the same code.
- One-shot `Engine::eval*` and the top-level `eval*` functions project
  owned, `serde_json` and `Roots` input the same way.
- The CSE compile pass is one post-order walk instead of re-walking
  subtrees at every node; a projection binary-searches wide read sets;
  template keys are borrowed instead of copied per evaluation; compiling
  a borrowed `&OwnedDataValue` no longer deep-clones it; `split`, stepped
  string `slice`, `format_date`, `parse_date`, `now` and `missing` copy
  less.
- The second round of fixes in this release, measured against the tree
  before it, moves the canonical bench geomean +1.0% on the suites whose
  cases did not change; macro suites stay within +3% (`checkout-40`
  +1.4%).

### Changed (tooling)

- The `Cargo.lock` of every shipping workspace is committed and releases
  build `--locked` with a pinned toolchain; CI gains cargo-semver-checks,
  cargo-deny, a docs check, a WASM size gate, fuzzing and weekly macOS /
  Windows runs, and the release runs all of CI on the tag before
  publishing. Integration tests declare their `required-features`.
- **Dependency updates.** Every Rust lockfile refreshed (`napi` 3.14.2
  in the Node binding). UI: `@xyflow/react` 12.12.0 (its bundled base
  CSS regenerated), `vite` 8.3.3, `vitest` 5.0.3, `eslint` 10.12.0,
  `typescript-eslint` 8.71.1, `lucide-react` 1.52.0 and smaller bumps;
  `source-map-js` 1.2.2 (#82, an event-loop DoS advisory). TypeScript stays on
  6.x until `typescript-eslint` admits 7. Node: `@napi-rs/cli` 3.10.8.
  JVM: `maven-jar-plugin` 3.5.1. .NET, Python, PHP and Go were already
  current.
- The GitHub release attaches the `@goplasmatic/datalogic-ui` tarball
  again; the asset step looked for the package one directory too deep.

## [5.7.1] - 2026-10-01

### Security

- **JVM: jackson-databind 2.22.2 → 2.22.3** (#78), fixing
  [GHSA-cxp5-3px4-pw24](https://github.com/advisories/GHSA-cxp5-3px4-pw24)
  (quadratic forward-reference completion) and
  [GHSA-wv8q-qhhj-9h54](https://github.com/advisories/GHSA-wv8q-qhhj-9h54)
  (unknown raw type IDs retained), both rated high. jackson-databind is a
  runtime dependency of `io.github.goplasmatic:datalogic`, so JVM users
  should take this release.
- **UI tooling: brace-expansion 5.0.9 → 5.0.12** (#79), fixing
  [GHSA-q2hr-2g5m-vwhr](https://github.com/advisories/GHSA-q2hr-2g5m-vwhr).
  A development dependency of the UI build; nothing it touches ships in a
  published package.

### Changed

- **Dependency updates across the bindings.** .NET: `System.Text.Json`
  10.0.12 (a runtime dependency of the NuGet package),
  `Microsoft.SourceLink.GitHub` 10.0.401, `Microsoft.NET.Test.Sdk`
  18.10.1. JVM: `maven-compiler-plugin` 3.16.0, `maven-surefire-plugin`
  3.6.0. Node: `@napi-rs/cli` 3.10.5. The Rust crates, Python (maturin
  1.15.0), PHP (`phpunit` ^13) and Go were already current.

### Fixed

- **`var` with a computed path and a default returned `null`.** In
  `{"var": [path, default]}` where `path` is an expression (or an array
  literal) rather than a string or number, the runtime read the default
  as a second path segment, the way `val` reads its arguments. So
  `{"var": [{"cat": ["user.", {"var": "field"}]}, "n/a"]}` came back
  `null` whether or not the path existed. It now takes the default only
  when the path misses, exactly as a literal-path `var` does (a present
  `null`, `0`, `""` or `false` is returned as is). The same rule could
  also disagree between the default engine and `trace()` / engines built
  with constant folding off, because folding sometimes turned the path
  into a literal first. A `var` with a computed path and no default is
  unchanged. Found by the property tests.

## [5.7.0] - 2026-10-01

### Fixed

- **Evaluating against an `&OwnedDataValue` copied the whole context first
  (#76).** Every evaluation cost O(size of the context) however little the
  rule read: the `EvalInput` impl deep-copied each string, object key and
  tensor buffer into the arena before the rule ran. It now borrows them
  through `OwnedDataValue::view_in` and builds only the array and object
  spines, so the cost follows the number of containers rather than their
  bytes. The one-shot entry points (`Engine::eval` / `eval_str` /
  `eval_into`, the top-level `datalogic_rs::eval*` helpers and the traced
  `eval` / `eval_str` / `eval_into`) also cloned the owned value before
  that copy; they now borrow it. Results are unchanged; every suite case
  now runs through each input type and must agree.

  Reading one field from an 8 MB owned context (one 8 MB string plus 8,192
  short ones) went from 278 µs to 20 µs through `Engine::evaluate`, and
  from 583 µs to 20 µs through `Engine::eval`. What remains is the 8,192
  array slots.

- **`merge` and other collection operators were charged one operation
  however many items they moved (#77).** Under `ops_budget`, an
  accumulator such as
  `{"reduce": [xs, {"merge": [{"var": "accumulator"}, [{"var": "current"}]]}, []]}`
  copied n(n+1)/2 items over n inputs while the count grew linearly, so
  a budget meant to stop a runaway rule never tripped. Each of these now
  charges, before the work, one operation per item it copies or examines:
  `merge` per item of each array argument, `in` per item of an array
  haystack, `missing` / `missing_some` per path of a path list that comes
  from data, `keys` / `values` / `entries` per key, and `slice` with a step
  other than 1 per item produced. A contiguous `slice` still borrows its
  source and costs only its node. String operators are not yet priced by
  length.

  Rules using these operators now report higher counts. The count was
  never stable across versions (see
  [Operation Budget](./docs/src/advanced/operation-budget.md)), but a
  budget calibrated tightly against 5.6.0 on such rules may need
  re-metering.

- **More operators did work the budget never saw.** A follow-up audit to
  #77 measured rules charged up to 2,000 times less than the work they did:
  - `distinct` and `group_by` compare each item with every value kept so
    far, n(n-1)/2 comparisons over n distinct values, and were charged n.
    They now charge each comparison.
  - Iterating an object (`map`, `filter`, `all`, ... over an object) with a
    literal body was charged 1 however many keys it had. It is now charged
    1 per key, like an array's 1 per item.
  - String operators were charged their node only, so a `cat` accumulator
    in `reduce` copied n² bytes for a linear count. They now charge 1 per
    whole 64 bytes of string they read (shorter strings stay free), and
    `cat` and `split` 1 per item or part on top.
  - Equality between two arrays or two objects (`==`, `===`, `in`,
    `switch`, `distinct`, ...) walks both structures; it now charges each
    level as the comparison reaches it.
  - `sort` charges n·⌈log₂ n⌉ for its comparisons, one-argument arithmetic
    over an array charges 1 per item, and the tensor constructors and
    `stack` / `concat` charge `max(read, produced)` for a zero-element
    result as they already did for any other.

  [Operation Budget](./docs/src/advanced/operation-budget.md) lists every
  charge, and what is still priced at its node alone.

- **The remaining per-call copies of the context are gone.**
  - A `&serde_json::Value` input borrows its strings and keys instead of
    copying each into the arena, so it costs what an owned value costs:
    the array and object spines.
  - The one-shot entry points (`Engine::eval*`, `datalogic_rs::eval*`,
    traced `eval*`) given JSON text used to parse it into an owned tree,
    copying every string to the heap, then build an arena view of that.
    They now parse straight into the per-call arena, borrowing unescaped
    strings from the text. Given a `serde_json::Value`, they view it in
    place instead of converting it to an owned value first.

### Added

- **`Engine::eval_as` / `Session::eval_as`** convert the result straight
  into any `FromDataValue` output (`OwnedDataValue`, `String`,
  `serde_json::Value`). For a `serde_json::Value` that is one conversion,
  where `eval_into::<serde_json::Value>` builds the value and then
  deserializes it into a second one.
- **`ParsedData::from_value` and `ParsedData::from_owned`** build a
  reusable handle from a `serde_json::Value` or an `OwnedDataValue`, not
  only from JSON text. One copy at construction; every evaluation after
  that costs nothing to bring the data in.

- **Node: `DataHandle.fromValue(value)`** builds a handle from a JS value
  without a JSON round trip.
- **Python: `DataHandle(value)`** accepts any JSON-shaped value (`dict`,
  `list`, number, `bool`, `None`), not only JSON text. A `str` is still
  parsed as JSON.

### Changed

- **`datavalue-rs` floor raised to 0.3.1**, the release that adds
  `OwnedDataValue::view_in`.

## [5.6.0] - 2026-09-20

### Fixed

- **`val` scope levels could not reach an enclosing iterator's element
  (#74).** Inside two nested iterators no form reached the outer element:
  `[[0]]` and `[[1]]` both read the current one, and `[[2]]` and every higher
  level read the root. `{"val": [[N], "index"]}` was worse: it ignored `N`
  and always returned the innermost index, at any nesting. Rules
  that needed a value from the enclosing element had to thread it through a
  `reduce` accumulator.

  Two defects combined in the frame arithmetic. `levels_up == 1` returned the
  *top* frame, so `[[1]]` aliased `[[0]]` and one level of addressing was
  wasted; and the clamp to the root fired one frame early, so the outermost
  frame was never addressable; at two levels of nesting that frame *is* the
  parent, which is why exactly that case was dead. A third, separate defect
  made metadata level-independent.

  Levels now come in pairs, matching the `above` chain of the reference
  implementation this form comes from: a level reads data from the frame
  `ceil(N / 2)` iterators out, so `[[1]]` and `[[2]]` are the enclosing
  element and `[[3]]`/`[[4]]` the one beyond it, while `index` and `key` read
  the metadata of the frame `N / 2` out, on odd levels only. Every frame is
  now addressable, the outermost included.

  From inside a nested `map`:

  | | 5.5.0 | 5.6.0 |
  |---|---|---|
  | `{"val": [[1], "k"]}` | `null` | the enclosing element's `k` |
  | `{"val": [[2], "k"]}` | `null` (root) | the enclosing element's `k` |
  | `{"val": [[3], "index"]}` | the inner index | the enclosing index |
  | `{"val": [[4], "tag"]}` | root | root |
  | `{"val": [[9], "tag"]}` | root | root |

  **Data addressing is unchanged for a rule with a single iterator**, which
  is the overwhelming majority: at one frame deep every level from `[[1]]` up
  still resolves to the root, and `[[1], "index"]` / `[[1], "key"]` are
  unchanged. The change affects a level of `2` or more *inside nested
  frames*, which 5.5.0 collapsed to the root. Three shapes do change at any
  depth, including at one frame and at no frame at all: a bare
  `{"val": [[N]]}`, an *even* level with `index` / `key` (now an ordinary
  field name, where it used to be the innermost index), and `index` / `key`
  at a level that names no metadata frame (now `null`, including at root
  depth where 5.5.0 fell through to a data field of that name). A `reduce` body and a `try` catch
  arm are frames too, so `{"try": [risky, {"val": [[2], "fallback"]}]}` nested
  inside an iterator now reads that iterator's element rather than the root;
  see [MIGRATION.md](./MIGRATION.md).

  Two further changes fall out of the model. A bare `{"val": [[N]]}` is now a
  level marker naming the frame itself, where it used to be a path walk
  looking up a key literally named `"N"`. And `index`/`key` resolution is now
  total: at a level that names no metadata frame, or on a frame that carries
  none (`reduce`, a catch arm, `key` over an array), it returns `null` instead
  of falling through to a data field of that name.

- **A bare `{"val": [[N]]}` meant different things on different compile
  paths.** The marker was only recognised where the compiler had already
  folded `[N]` into a literal value. A compile that skips folding (every
  `Engine::trace()` run, so the UI debugger and the bindings' trace APIs, and
  any engine built `with_constant_folding(false)`) left it an unfolded array
  node, fell through to the runtime resolver, and read the key `"N"` instead.
  Both paths now read it as a level marker.

- **A level marker is an array of exactly one number.** The arity was never
  checked, so `{"val": [[0, 1]]}` was read as level 0 with the `1` dropped
  without an error, where it had been (and is again) a path chain walking index 0 then
  index 1. `{"val": [[N, junk], "path"]}` is no longer level `N` either; 5.5.0
  accepted that shape and the reference implementation never has.

- **A numeric path segment reads an object's numeric key.** `{"val": ["a", 0]}`
  reached the key `"0"` through the interpreted resolver and through
  `{"val": 0}`, but compiled to an array-only segment that returned `null` on
  an object. It now compiles to the same segment the string `"0"` does, which
  also settles `{"val": [[0], 0]}`, where the two paths disagreed outright.
  Present since v5; unrelated to #74, fixed here because the compile-path
  audit that found the two above turned it up as well.

### Changed

- **145 conformance cases for the full level matrix** (`scopes-nested.json`):
  levels 0-9 at nesting depths 1-4 for data, `index` and `key`, the bare level
  form, negative levels, the root depth where no frame is pushed, and one case
  per frame-pushing operator (`filter`, `all`, `some`, `none`, `reduce`,
  `try`, `group_by`, `sort`, `distinct`) since their frame shapes differ, plus
  `var`/`val` parity on the level forms and computed-segment and
  computed-level blocks that run the same levels through the interpreted
  resolver. The file closes with the reported case verbatim: 23 cases on the
  reporter's own data and rule shell, one per row of the report's table, the
  cross-product its `reduce` workaround existed for, and the single-iterator
  controls the report used. Expectations are derived from the model and
  cross-checked cell by cell against json-logic-engine: the engine now agrees
  with it on all 160 cells of the matrix, where before it diverged on 75.

  Parity with that engine holds for every level it resolves, with three
  deliberate exceptions, each returning something useful where it returns
  `null`: an odd level with a non-metadata path falls through to the next
  frame out (this is what keeps `[[1], "field"]` meaning "the root" inside a
  single iterator), a level past the outermost frame clamps to the root, and
  `{"val": [[0], "index"]}` stays the current index. Parity is also limited
  to iterator nesting: a `reduce` or `try` frame consumes one level here and
  two there.

- **The suite runner evaluates every case on every compile path.** Each of
  the 1,953 cases now runs three times (the default engine, one built
  `with_constant_folding(false)`, and `Engine::trace()`), and a disagreement
  between them fails the case ahead of its own `result` / `error`
  expectation. The suites ran the default path alone before, which is how all
  three compile-path defects above stayed invisible: each of them produced a
  defensible answer on the path the suites exercised.

- **The filter fast path keeps a narrower set of hoistable operands.** A
  `[[2]]` reference inside a nested `filter` used to clamp to the root, which
  made it loop-invariant; it now names the enclosing element, so it takes the
  general path. Hoisting itself is unchanged: only a root-bound operand
  resolves to the same frame when it is dispatched one frame shallower, which
  is what `is_filter_invariant` already required.

## [5.5.0] - 2026-09-12

### Added

- **Operation budget (`budget` feature, off by default).** A per-evaluation
  operation counter with a hard abort, so the work an untrusted rule may do
  can be bounded without a wall-clock timeout. `max_recursion_depth` only
  ever bounded boundary re-entry; a `map` over a large input nested inside
  another `map` is one boundary call doing N x M items of work, and until
  now nothing capped it.

  A count is the right shape for this where a timeout is not: it is
  deterministic (the same rule over the same data charges the same number
  on every machine, so a rule accepted in staging is accepted in
  production), it is charged *before* the work rather than measured after
  it, and the failure is attributable: `BudgetExceeded` carries the node
  breadcrumb like every other engine error.

  One operation is one dispatched node, one item an iterator examines, or
  whatever an operator charges for the data it moves. Literals and
  constant-folded subtrees cost nothing, and a CSE-memoised subtree is
  charged once. The per-item charge is taken when an iterator's source
  resolves, *before* the operator picks between its compile-time fast paths
  and the general path: several predicate and body shapes are recognised at
  compile time and evaluated inline without dispatching the body, and
  charging per dispatch would have made "does this rule fit its budget"
  depend on which shape the populate pass happened to recognise.

  Surface: `EvaluationConfig::ops_budget` (engine-wide, and reaching every
  binding through the existing `from_json_str` wire format as the
  `ops_budget` key), `Engine::evaluate_metered` / `Session::eval_metered`
  (per call, returning `Metered { value, ops }`),
  `Engine::resolve_ops_budget` (the "explicit, else configured, else
  unbounded" precedence every binding's optional-budget form goes
  through), `EvalContext::charge` for custom operators, and
  `ErrorKind::BudgetExceeded { budget, spent }`.
  `charge` is always present (a no-op when the feature is off), so a
  custom operator can call it without a `cfg` of its own.

  `try` observes `BudgetExceeded` but cannot recover from it: the counter
  stays past its ceiling, and `try` propagates rather than moving to its
  next arm. Without that carve-out a literal catch arm would return without
  dispatching, and a rule could catch its own budget failure and spend the
  budget in a loop.

  A Cargo feature rather than an always-on `Option<u64>` because the cost
  is measurable: self benchmark `--all`, paired runs on one
  machine, 22.75 ns/op with the feature off and 23.56 ns/op with it
  compiled in and no budget set (+3.6%). The feature-off number is
  unchanged from before the feature existed; builds that do not want a
  counter compile out the counter, the compare and the error variant.

- **The tensor family now charges through that counter.** `charge()` in
  `operators/tensor/` stopped being a no-op; every operator prices itself
  at `max(elements read, elements produced)` before it allocates, so a rule
  that would build a billion-element tensor is refused rather than run and
  then reported. This is what the family's arithmetic-free line was for.

- **Per-call metering in the JS and Python bindings.** `Engine.evalMetered`
  / `Rule.evaluateMetered` / `Session.evaluateMetered` (WASM),
  `Engine.evalMetered` / `Rule.evaluateMetered` (Node), and
  `Engine.eval_metered` / `Rule.evaluate_metered` (Python) evaluate under a
  budget and report what was spent. The C ABI (and the Go, JVM, .NET and
  PHP bindings built on it) carry the engine-wide `ops_budget` config key
  only; a per-call entry point there can follow.

- **`budget` and `spent` on binding errors.** The Node and Python error
  bridges now attach the two figures to a `BudgetExceeded` error. They are
  the one kind-specific pair carried as structured fields, because they are
  the only variant extras a caller has to act on: recovering means choosing
  a larger number, and these are what that choice is made from.

- **Operation budget in the UI and Studio.** `DataLogicEvaluationConfig`
  gains `ops_budget`, the Engine settings panel gains an "Operation budget"
  field (blank means unlimited), and the `useWasmEvaluator` hook gains
  `evaluateMetered(logic, data)` returning `{ value, ops }`. The Studio
  reports what every evaluation spent as an *N ops* badge on the Result
  panel (visible on success, not only when a rule trips a ceiling) and
  renders `BudgetExceeded` with its `budget` / `spent` chips and the usual
  node highlight. The budget rides along in share links like every other
  engine setting.

- **Three tensor examples in the Studio's Examples menu**: "Model Input
  Batch" (normalize and stack a request batch), "Model Output Labels"
  (`argmax` a logits tensor and label the winners), and "One-Hot Encode".
  The tensor operators had been in the UI's registry and insert palette
  since 5.5.0 with nothing in the examples menu to find them from.

- **Budget and tensor test coverage in every binding.** A budget suite for
  the core (28 cases: what the count means, one per fast path, the abort,
  the entry points, custom-operator charges, every tensor operator's charge
  against the table it was specified with, and a tensor rendering as the
  tagged form through `eval_str`, nesting and trace) plus per-binding suites for
  WASM, Node, Python, the C ABI, Go, JVM, .NET and PHP. The C-family
  suites also pin that a tensor round-trips through those bindings as the
  tagged JSON form, which is the property that let the family ship without
  an FFI change.

- **Tensor operators (`tensor` feature, off by default).** A marshalling
  family over datavalue 0.3's `Tensor` variant: a dtype, a shape, and one
  row-major contiguous byte buffer that travels through a rule without
  expanding into `Array` nodes. JSON has no tensor, and anything that
  marshals JSON into a model's inputs and its outputs back into JSON needs
  one value that is neither a scalar nor a JSON array. Twenty operators:
  constructors (`tensor`, `zeros`, `full`, `scatter`, `rle_expand`,
  `one_hot`), shape moves (`stack`, `concat`, `unstack`, `reshape`,
  `transpose`, `pad`, `crop`, `gather`), and readers (`cast`, `normalize`,
  `argmax`, `to_list`, `shape`, `dtype`). No new dependency.

  The family has no arithmetic, by design. Every operator's cost is proportional to the
  data it moves, which is what will make it honest to price through the
  planned per-evaluation operation budget; a matmul reads 2n² elements and
  does n³ multiplies, so pricing it by data moved under-counts by an
  unbounded ratio. That line is also what keeps the family small.

  A tensor crosses the JSON boundary as datavalue's tagged
  `{"tensor": {"dtype", "shape", "data"}}` form, with `data` little-endian
  base64. That one form is the operator call, the form the engine
  emits, and the form the decoder accepts, so serialized output pasted back
  into a rule evaluates to the tensor it came from. The text-returning
  bindings carry it with no FFI change; the Python binding returns the same
  tagged dict.

  As a value: truthy iff its element count is non-zero (so a zero-size
  tensor is falsy like an empty array, and a 0-d tensor is truthy), `type`
  is `"tensor"`, no numeric coercion, `sort` ranks it after `object` and
  orders by dtype then shape then payload, and `==` / `===` are structural
  between two tensors while a tensor against any other type follows
  `loose_equality_errors` exactly as an object does. The family is never
  constant-folded and never memoized by the CSE pass: folding
  `{"zeros": [[128, 128], "f32"]}` would bake a 64 KB literal into the
  compiled rule.

  The byte-moving operators move `size_of()`-byte cells and never interpret
  one, so they cover every dtype including `f16` / `bf16` with no `half`
  dependency; `zeros` joins them, since an all-zero buffer is valid for
  every dtype. The element-wise operators need the new `tensor-half`
  feature before they will touch `f16` / `bf16`.

- **90 conformance cases across four tensor suites** (`tensor/construct`,
  `tensor/shape`, `tensor/read`, `tensor/value`), now 1,804 cases across 63
  suites. Expected base64 is computed independently of datavalue's encoder,
  so the wire format is checked rather than asserted against
  itself.

- **16 conformance cases for scope resolution and filter hoisting**
  (`scopes.json` and `iterators.extra.json`). Before them, the battery
  had no rule nested deeply enough to distinguish a correct
  interior-frame resolver from a broken one (every existing leveled `val`
  resolved either to the current frame or, via the clamp, to the root), and
  nothing exercised the filter hoisting rule at all.

### Changed

- **The trace collector is boxed inside `ContextStack`.** 56 bytes of
  per-evaluation stack traffic that every evaluation in a trace-enabled
  build paid whether or not it traced; the one allocation now lands only on
  the traced path. This is what paid for the budget counters: the stack
  stays under its 256-byte bound, at 224 bytes.

- **`datavalue-rs` 0.2.3 → 0.3, which raises this crate's MSRV to 1.98.**
  The floor is inherited rather than chosen: the dependency is not
  optional, so every build needs 1.98 whether or not `tensor` is enabled.
  Nothing in this crate uses a 1.98 language feature; its own floor is
  still 1.85. Downstream consumers pinning an older toolchain must either
  stay on 5.4.x or move to 1.98.
- **Nested `if` statements collapsed into let-chains.** Mechanical, no
  behaviour change; 47 sites that predated the (now lifted) 1.85 floor.

- **Compile-time scope resolution.** Variable references now carry the
  frame they resolve against, computed once at compile time by a new
  `compile/scope.rs` pass, instead of the engine probing `ctx.depth()` on
  every evaluation. Internal only: every rule evaluates to exactly what
  it did before, clamp and level semantics untouched. Rules that read an
  outer scope from inside an iterator benefit most: the `scopes` suite
  drops 21.7% (73.4 ns to 57.5 ns per evaluation) and `val.extra` 13.4%,
  with the non-folded geomean down 1.4%.
- **One source of truth for the frame model.** `compile/scope.rs` now owns
  `frames_pushed_for_child`, which says whether an argument position runs
  under a pushed context frame. The CSE pass reads the same function
  instead of its own copy, so the two can no longer disagree. An operator
  that pushes a frame must register its argument position there; a
  debug-only oracle cross-checks every resolution against the runtime walk
  and fires on the first test that exercises an omission.

- **The evaluation context no longer carries ancestor-frame storage rules
  never use.** `ContextStack` is rebuilt on every evaluation, and more than
  half of it was a four-slot inline buffer for ancestor frames. A census of
  the conformance corpus found 86.3% of rules never push a context frame at
  all and 99.1% never populate that buffer; an ancestor frame is not even
  addressable until three levels of iterator nesting. The compiler now
  reports whether a rule can read one, frames are restored from a token
  handed back by the pusher rather than from the ancestor list, and the list
  itself is maintained only when it can be read. `compatible`
  improves 15.2% (10.09 to 8.56 ns per evaluation) and
  `comparison/lessThan` 6.9%, with no cost to deeply nested rules.

### Fixed

- **`tests/tensor_test.rs` failed under `--features tensor,serde_json`.**
  One case used templating without the file being gated on it. Split into
  its own `#[cfg(feature = "templating")]` test.

- **The conformance harness can now run under partial feature sets.** The
  suite index lists every suite, but a build without `ext-control` cannot
  evaluate `switch`, so the battery failed with "Unknown Operator" on any
  configuration between `--all-features` and `--no-default-features`. That is
  why CI's feature matrix only *built* its legs. The runner now skips a case
  whose operators this build did not compile in, reporting the count, and a
  case may declare `"requires": ["datetime"]` for the residual class where a
  feature changes value semantics rather than adding an operator. Six
  under-gated integration tests were fixed alongside: two now use a baseline
  operator so they run everywhere, four gained the `#[cfg]` they were missing.
  Under `--all-features` nothing is skipped, so existing coverage is
  unchanged. A new `feature-combos` CI job runs the battery across six
  configurations.

- **Filter fast path hoisted operands it could not safely hoist.** The
  strict-equality filter fast path evaluates a "loop-invariant" predicate
  operand once, without the per-item frame, but it classified *any*
  `{"val": [[N], …]}` as invariant. Two shapes therefore disagreed with
  the general path: a predicate reading `index` or `key`, which resolve
  against the current frame whatever the level, and a `[[1]]` reference
  inside a filter that is itself nested one or more frames deep, where
  `[[1]]` names the current item. Both returned wrong rows without an error. For example,
  `{"filter": [{"var":"xs"}, {"===": [{"var":"a"}, {"val":[[1],"index"]}]}]}`
  over `[{"a":0},{"a":1},{"a":2}]` matched nothing instead of everything.
  Hoisting is now gated on the compile-time scope binding: only a literal
  or a reference that provably resolves to the root input is hoisted, since
  neither reads the frame stack; everything else takes the general path.

## [5.4.0] - 2026-08-31

### Added

- **WASM and Node: `templateKeyEscape` engine option.** Exposes the core
  crate's `with_template_key_escape` through both JS bindings, so a
  template can emit a key that would otherwise be swallowed as an
  operator: with `new Engine({ templating: true, templateKeyEscape: '$' })`,
  `{"$type": ...}` emits the key `type` instead of running the `type`
  operator and `{"$$type": ...}` emits a literal `$type`. Unset by
  default. WASM also accepts it as `CompiledRule`'s fourth argument,
  alongside `config`. Construction rejects anything other than a
  one-character string (`InvalidArguments`) rather than ignoring it.
- **Templating: opt-in `$`-prefix escape for object keys.**
  `Engine::builder().with_template_key_escape('$')` makes exactly one
  leading prefix strip from every template key, and stops an escaped key
  from resolving as an operator, so `{"$type": ...}` emits the key `type`
  instead of running the `type` operator, and `$$type` emits a literal
  `$type`. Recovers the ~60 built-in names (plus any registered custom
  operator) as output keys. The prefix is a `char` rather than a fixed `$`,
  since `$` already begins real keys in MongoDB and JSON Schema payloads.
  Off by default: without it, `$`-prefixed keys pass through verbatim as
  before. Requires `feature = "templating"` and templating mode.
- **WASM: `builtinOperatorNames()`, `Engine.evaluateWithTrace`,
  `Engine.customOperatorNames()`.** The module-level
  `builtinOperatorNames(): string[]` mirrors
  `Engine::builtin_operator_names()`; `Engine.evaluateWithTrace(logic,
  data): string` returns the same envelope as the top-level
  `evaluateWithTrace` while honouring the engine's templating mode,
  config, and custom operators; `Engine.customOperatorNames(): string[]`
  lists the registered custom operators.
- **Node: `builtinOperatorNames()` and `Engine.customOperatorNames()`.**
  Same shapes as the WASM additions, so authoring tooling can read the
  full operator vocabulary from either JS package.

### Changed

- **`date_diff` rejects unknown units.** An unrecognised unit now raises
  `InvalidArguments` (`date_diff: unknown unit ...`) instead of
  returning `0`. Accepted units are `days`, `hours`, `minutes`, `seconds`,
  and `milliseconds`; `milliseconds` is now documented alongside the
  others.
- **Conformance battery is now 59 suites / 1,698 cases**, after the
  regression suites below landed.
- **Dependency refresh across every ecosystem.** `cargo update` over all
  six Rust workspaces, `npm` over the three JS packages, plus `composer`,
  Maven and NuGet. Requirement bumps worth calling out: the Python
  binding's `self_cell` floor moves 1.2.2 → 1.3.0 (matching the core
  crate), JVM `jackson-databind` → 2.22.2 and JUnit 5.14.4 → 6.1.3, .NET
  `Microsoft.NET.Test.Sdk` → 18.9.0 / `xunit.runner.visualstudio` → 4.0.0
  / `Microsoft.SourceLink.GitHub` → 10.0.400, and the release workflow's
  maturin pin 1.13.3 → 1.15.0. `cargo audit`, `npm audit` and
  `composer audit` are clean. The one surviving `cargo audit` warning
  (RUSTSEC-2026-0097, `rand` 0.7.3 via `jsonlogic-rs` → `phf` 0.8) is
  reachable only through the dev-only benchmark crate's opt-in
  `subject-jsonlogic-rs` feature and ships in nothing; `jsonlogic-rs`
  0.5.0 is its own latest release, so there is no upgrade path.
- **.NET builds on the 10.0.x SDK.** `dotnet-version` moves from `8.0.x`
  to `10.0.x` in CI and both release workflows, which the .NET 10-wave
  test toolchain needs. `TargetFramework` stays `net8.0`; only the build
  SDK moved, so consumers on .NET 8 are unaffected.
- **TypeScript held at `~6.0.3`.** TypeScript 7.0.2 is npm `latest`, but
  typescript-eslint 8.68.0 still declares `typescript >=4.8.4 <6.1.0`, so
  taking 7.x would break `npm run lint`. 6.0.3 is the top of the 6.x
  line; the hold lifts when typescript-eslint supports TypeScript 7.
- **`wasip2` stays at 1.0.1** under the MSRV-aware resolver: 1.0.4
  requires Rust 1.87 and the crate's floor is 1.85. Likewise `smallvec`
  stays on the 1.x line, since 2.0 has only alpha releases.

### Fixed

- **`to_json` round-trips a misused `and`/`or`/`if` again.** An operator
  in that family given a non-array argument compiles to a deferred
  `InvalidArgs` marker, which serialised to the placeholder
  `{"<invalid args>": null}`. That is not JSONLogic the engine reads
  back: in templating mode it re-parsed as an ordinary output field, so
  an erroring rule round-tripped into a *successful* one returning
  `{"<invalid args>": null}` as data; outside templating it re-parsed as
  an unknown operator, losing which op failed. The marker now
  serialises as the offending rule verbatim, `{"<op>":
  <args>}`, which recompiles to the same node and raises the same error.
  The marker retains its raw arguments to make that possible, which also
  covers `format_date` / `parse_date` rejected for a bad literal
  timezone, where the arguments are a well-formed array. `trace.rs` no
  longer carries its own copy of the rendering, so the debugger's
  expression tree shows the real sub-expression and agrees with its
  steps. `CompiledNode` stays at 48 bytes.
- **`and` / `or` constant folding dropped dynamic arguments.** With a
  literal in trailing position, folding could discard the dynamic
  arguments before it or strip a trailing identity literal.
  `{"or": [{"var": "a"}, "fallback"]}` now returns the variable when it
  is truthy, and `{"and": [{"var": "a"}, "x"]}` returns `"x"` when `a`
  is truthy, matching unoptimised evaluation. Regression cases live in
  `control/and.json` and `control/or.json`.
- **`try` now hands engine errors to the catch arm.** Before 5.4.0 only a
  `throw` payload reached the catch arm; an engine-raised error left the
  original data in scope. The catch arm now sees `{"type": ...}` for
  every error: `"Unknown Operator"` for an unknown operator, and the
  error's message text otherwise (the canonical `"Invalid Arguments"`
  for argument-shape errors; an operator-specific message such as
  `date_diff: unknown unit ...` where the operator reports one). A
  missing variable is still not an error (`var` returns `null`), so
  `try` does not fall back on absent data.
- **WASM packaging.** The wasm-bindgen start stub is no longer exported
  as `init`, and `pkg/bundler` no longer receives a `commonjs`
  `package.json` override (the bundler target is ESM).

### Added (UI)

- **Engine settings and custom operators in the editor.** `DataLogicEditor`
  accepts `config` (preset, NaN and division-by-zero handling, truthiness,
  numeric coercion, recursion cap) and `customOperators`; both apply to the
  result and the trace, and the toolbar summarises non-default settings. The
  Studio exposes them in an Engine settings panel and carries them in share
  links.
- **Insert menu and shortcuts.** An Insert toolbar button (Cmd/Ctrl+K) adds an
  argument to the selection, wraps it, or targets the root; Cmd/Ctrl+D
  duplicates the selected node.
- **Step timeline and failure reporting.** The debugger lists every step with
  its node, iteration, context and result, with click-to-jump. The node on the
  engine's failure breadcrumb is highlighted with its error, and a rule that
  fails to compile reports the error in a banner above the diagram.
- **flagd operators in the palette.** `fractional` and `sem_ver` join the
  registry under a new "Feature Flags" category, so every operator the engine
  accepts is documented and insertable.
- **Per-operator documentation links** in the properties panel, pointing at
  that operator's page on the docs site.
- **Test suite (about 1,100 vitest cases).** The suite evaluates every
  operator help example against the bundled engine, round-trips a corpus
  covering every operator through the node graph, asserts that real trace
  envelopes map onto the diagram, and checks every shipped sample against its
  expected result.

### Changed (UI)

- **Samples cover every operator family**, including `switch`, `??`,
  `try`/`throw`, `type`, `keys`/`values`/`entries`, `group_by`, `distinct`,
  `sort` with a key extractor, `slice` with a step, `sem_ver`, `fractional`,
  IANA timezones and iteration metadata. Loading a templating sample switches
  the mode on.
- **`data` accepts any JSON value** (object, array or scalar) in the component,
  the Studio and the embed, matching the engine.
- **One CSS import.** React Flow's base styles were already vendored into
  `styles.css`; the redundant second import is gone from the embed, the
  examples and the docs.
- **Dependency cleanup.** Playground-only packages (`@msgpack/msgpack`,
  `fflate`, `@fontsource/*`) and the WASM package moved to devDependencies, so
  consumers no longer install them; the release workflow now rewrites the
  devDependency pin.
- **Dead code removed**: the legacy `LogicEditor` component, `AddArgumentMenu`,
  and the unused per-node evaluation hook.
- **Vite 8.2 deprecations cleared.** The four Vite/Vitest configs use
  `import.meta.dirname` instead of `__dirname`, ahead of the native config
  loader becoming the default, and the embed build declares
  `codeSplitting: false` in place of the deprecated `inlineDynamicImports`.
  The embed bundle is byte-identical across the change.

### Fixed (UI)

- **Serialization round trips.** Editing a rule no longer corrupts it:
  if/else-if chains kept duplicated operands, `switch`/`match` dropped a case
  whose value was `null` (and every case after it), multi-segment `val` paths
  lost segments, `var` defaults were dropped on selection, `exists` paths were
  emitted as one dotted key, and templating structures lost inline values and
  nesting.
- **Editing operations.** Fixed argument reindexing after a deletion,
  duplicate/paste/wrap on structure and fixed-slot parents, argument add and
  remove on `if`, `switch` and `exists`, and clone id collisions.
- **Iteration metadata.** The editor emitted `{"val": "index"}`, which the
  engine reads as a plain key lookup; it now emits `{"val": [[1], "index"]}`.
- **Operator help matched to the engine.** The help no longer lists wrong
  arities (`sort`, `??`, `parse_date`/`format_date`, `reduce`), wrong results
  (`all` on an empty array, `!`/`!!` on empty collections, `timestamp`
  normalisation), or capabilities the engine does not have (datetime property
  access on `val`, dot-notation paths for `exists`).
- **Trace mapping.** Steps now match their nodes through the engine's
  canonicalised expressions (`val`/`var` forms, `?:` and `match` aliases,
  nested `switch` cases, templating structures), so the diagram no longer
  falls back to synthetic nodes.
- **`ExecutionStep` type** matches the engine: `step_id` (not `id`), with
  nullable `result` and `error`.
- **Structured errors** in the debug panel show the type, failing operator,
  node breadcrumb and thrown payload, and are parsed from the error object's
  own properties rather than its message text.
- **Menus.** The Object category was missing from the canvas menu and the
  per-category cap hid `distinct`; every operator is now reachable.
- **Embed.** Canvas edits now reach the host through `onChange`, templating is
  supported (toolbar toggle and `data-templating`), and structured errors are
  displayed.
- **Duplicate edge ids** from structure nodes and `var` defaults, which made
  React Flow drop one of the two links.

## [5.3.0] - 2026-08-25

### Added

- **`Engine::builtin_operator_names()`**
  ([#65](https://github.com/GoPlasmatic/datalogic-rs/issues/65)).
  Iterator over every built-in operator key this build resolves: the
  JSONLogic baseline plus whichever extension families were compiled
  in, including the input aliases `var`, `?:` and `match`. Derived from
  the compiler's own lookup table, so it cannot drift from dispatch.
  Complements `custom_operator_names()` (since 5.0); the union of the two
  is the engine's full vocabulary, which authoring-side tooling needs
  under templating mode, where an unknown key is not an error but
  echoes back as data. Downstream consumers (dataflow-rs, Orion) can
  drop their hand-kept mirrors of the operator list.

## [5.2.0] - 2026-08-19

### Added

- **`group_by` and `distinct` operators** (`ext-array` feature)
  ([#63](https://github.com/GoPlasmatic/datalogic-rs/issues/63)).
  `{"group_by": [array, key_expr]}` collapses an array into
  `{key, items}` rows on a per-element key expression, insertion-ordered
  by first key occurrence; keys keep their evaluated type and group by
  strict deep equality. `{"distinct": [array]}` dedups by value,
  `{"distinct": [array, key_expr]}` by computed key; first occurrence
  wins in both forms. `group_by` and keyed `distinct` join the
  iteration class (never constant-folded, key expressions excluded from
  CSE); unkeyed `distinct` is pure and fold-eligible.
- **`keys` / `values` / `entries` operators behind a new `ext-object`
  feature** ([#63](https://github.com/GoPlasmatic/datalogic-rs/issues/63)).
  The object take-apart family: `entries` yields `[{key, value}]` rows
  the array vocabulary can iterate. `null` input yields `[]`; other
  non-object input errors. All four Rust-side bindings (and the C ABI
  consumers) enable the feature; pure Rust consumers opt in.
- **Optional trailing IANA timezone argument on `format_date` and
  `parse_date`**, backed by `chrono-tz` inside the `datetime` feature
  ([#63](https://github.com/GoPlasmatic/datalogic-rs/issues/63)).
  `format_date(ts, fmt, "Asia/Kolkata")` renders the instant as
  wall-clock time in the zone (the `"z"` token then reports the target
  zone's offset at that instant); `parse_date(s, fmt, zone)` reads a
  naive input as zone wall-clock and resolves it to the UTC instant.
  DST policy: ambiguous local times resolve to the earlier instant,
  nonexistent ones (spring-forward gap) error. Zone offsets come from
  chrono-tz's compiled-in table (no tzdata I/O), so `format_date` with
  a literal zone stays fold-eligible, and a literal *unknown* zone
  name is rejected at compile time through the operator-specialisation
  stage. Two-argument behavior is byte-for-byte unchanged.
- **Month- and weekday-name format tokens**: `MMM` → abbreviated month,
  `MMMM` → full month, `EEE` → abbreviated weekday, `EEEE` → full
  weekday, alongside the existing `yyyy MM dd HH mm ss` table and raw
  chrono `%` passthrough.

### Fixed

- **`jsonlogic_to_chrono_format` is now a single-pass longest-match
  scanner** instead of sequential `String::replace`. The replace chain turned `"MMM"`
  into `"%mM"` (rendering as a month number followed by a
  literal `M`); token families now disambiguate by length and a
  replacement can never be re-matched by a later token.

## [5.1.2] - 2026-08-10

### Added

- **Root `Makefile` with repo-wide targets.** `make lint`, `make fmt`,
  `make clippy`, `make clean` and `make clean-all` fan out over every
  Cargo manifest in the tree; root-level `cargo fmt --all` / `cargo
  clippy --workspace` / `cargo clean` skip the four bindings and the
  fuzz crate without a warning, because those are excluded workspaces. `make clippy`
  lints `bindings/wasm` against `wasm32-unknown-unknown` (so its
  `#![cfg(target_arch = "wasm32")]` test module is checked)
  and reports every crate's failures in one pass. See
  [DEVELOPMENT.md](./DEVELOPMENT.md#repo-wide-commands).

### Changed

- **CI and release validation lint through one shared composite action**
  (`.github/actions/rust-lint`) running the `make` targets above, so the
  clippy/fmt gate now covers all six Cargo manifests (it covered the
  root workspace only before) and release validation is structurally identical
  to PR CI instead of a mirrored copy that could drift.
- Dependency floors raised to current: `serde` 1.0.229, `serde_json`
  1.0.151, `smallvec` 1.15.2, `self_cell` 1.3.0, and dev-dependencies
  `tokio` 1.53 / `futures` 0.3.33.

### Fixed

- **Three high-severity dev-dependency advisories patched.** In the UI
  package: `brace-expansion` 5.0.8 → 5.0.9
  ([GHSA-rgw5-rvv9-x895](https://github.com/advisories/GHSA-rgw5-rvv9-x895),
  DoS via unbounded intermediate arrays; the 5.0.8 that 5.1.1 landed as
  a fix turned out to be inside this advisory's range) and `nanoid`
  3.3.16 → 3.3.18
  ([GHSA-2v37-7h3g-55p8](https://github.com/advisories/GHSA-2v37-7h3g-55p8),
  custom generators can loop indefinitely). In the Node binding:
  `js-yaml` 4.3.0 → 4.3.1
  ([GHSA-5p4m-2wfm-xmqj](https://github.com/advisories/GHSA-5p4m-2wfm-xmqj),
  CVE-2026-59870, quadratic CPU in `!!omap` resolution). All three are
  transitive and build-time only (via `eslint`, `vite`, and
  `@napi-rs/cli` respectively), so none ship to package consumers.
  `npm audit` reports zero vulnerabilities in both packages again.

## [5.1.1] - 2026-07-25

### Fixed

- **`reduce` fast paths disagreed with general dispatch above 2^53**
  ([#61](https://github.com/GoPlasmatic/datalogic-rs/issues/61)). Both
  the arithmetic fast path and the `reduce(map(...))` fused loop carried
  the accumulator as a raw `f64` across a two/three-mode state machine.
  General dispatch instead rebuilds a number every step, and the
  binary operators' overflow helper collapses a whole,
  exactly-`i64`-representable result back to an integer, which flips the
  *next* step from float math into exact integer math. Below 2^53 the two
  agree; above it they do not. Folding `[-9591485970090907; 6]` with
  `{"-": [current, accumulator]}` from `0.25` returned `0` on the fast
  paths and `1` through general dispatch. Both now fold through the same
  integer/float promotion the `+` / `-` / `*` operators use, so the
  representation decision is shared rather than mirrored. Found by the
  `fused_reduce_map_agrees` property test; the counterexample is pinned
  in `property_test.proptest-regressions`.

- **`TruthyEvaluator::Python` now behaves as documented.** All three
  dispatch sites matched `JavaScript | Python` and routed to the same
  implementation, so the variant was an alias rather than a distinct
  mode; the only test covering it asserted its `Debug` string. The one
  place the two languages differ is `NaN`, which Python
  treats as truthy and JavaScript treats as falsy. Both the evaluation
  path and the constant-folding path now implement that, and a test
  pins them in lockstep by running the same rule with folding on and
  off. Default truthiness is `JavaScript`, so JSONLogic conformance is
  unaffected; only engines configured with
  `TruthyEvaluator::Python` see a behaviour change, and only on values
  arithmetic produced (`NaN` has no JSON literal).

### Security

- **Third-party GitHub Actions are pinned to commit SHAs.** Every
  non-GitHub action resolved through a mutable tag or branch
  (`dtolnay/rust-toolchain@stable`,
  `pypa/gh-action-pypi-publish@release/v1`, `taiki-e/install-action@v2`,
  `shivammathur/setup-php@v2`, `PyO3/maturin-action@v1`,
  `peaceiris/actions-mdbook@v2`). The release workflow holds publish
  credentials for nine registries, so a retagged upstream action could
  have exfiltrated them. Human-readable refs are retained as trailing
  comments.
- **Workflow tokens scoped to least privilege.** `release.yml` defaulted
  to `contents: write` for every job, including the whole build matrix
  and every registry publisher. It now defaults to `contents: read`,
  with `contents: write` opted into only by `publish-go` (pushes the
  `bindings/go/vX.Y.Z` tag) and `github-release`. `ci.yml` had no
  `permissions:` block at all and so inherited the repository default;
  it now declares `contents: read`.
- **Removed an expression-interpolation sink.** `release-build-ui.yml`
  spliced `${{ inputs.version }}` into a shell script's text; the
  value now reaches the script through the environment.
- **Two high-severity dev-dependency advisories patched in the UI
  package.** `postcss` 8.5.16 → 8.5.23
  ([GHSA-r28c-9q8g-f849](https://github.com/advisories/GHSA-r28c-9q8g-f849),
  path traversal in previous-source-map auto-loading) and
  `brace-expansion` 5.0.7 → 5.0.8
  ([GHSA-mh99-v99m-4gvg](https://github.com/advisories/GHSA-mh99-v99m-4gvg),
  DoS via unbounded expansion). Both are transitive and build-time only
  (via `vite` and `eslint` respectively), so neither ships to consumers
  of `@goplasmatic/datalogic-ui`. The `brace-expansion` advisory
  covers `<= 5.0.7`, so the earlier 5.0.6 → 5.0.7 bump had landed inside
  the vulnerable range; only `npm audit` surfaced it, not the Dependabot
  alert list. `npm audit` now reports zero vulnerabilities.

### Changed

- Four private helpers that reimplemented `datavalue` methods verbatim
  are gone: three copies of `DataValue::as_str` (in `missing`,
  `comparison`, and `datetime`) and one of `DataValue::is_null`. The
  `flagd` operators' private object lookup now routes through the
  shared `object_lookup_field`, which carries the length and
  first-byte prefilter the rest of the crate already uses. No public
  API change.
- CI gains a `feature-matrix` job building each opt-in feature
  standalone. Until then `check` ran only `--all-features` and
  `--no-default-features`, so a cross-feature reference missing a
  `#[cfg]` compiled in both and broke only for users enabling a single
  feature. All ten features build clean today.
- The `c-abi-host` composite action moves to `actions/cache@v5`,
  clearing the Node.js 20 deprecation warnings on the C ABI and JVM
  binding jobs.

## [5.1.0] - 2026-07-17

### Added

- **Common-subexpression elimination (core).** JSONLogic has no `let`
  bindings, so rules repeat pure aggregate subexpressions verbatim. A
  new whole-tree compile pass detects structurally identical pure
  subtrees and shares one memoized evaluation per rule execution
  instead of recomputing each occurrence. The pass is invisible in
  every public observable (`to_json()`, trace trees, and error
  breadcrumbs are byte-identical to a non-CSE compile), and subtrees
  containing custom operators, `throw`/`try`, `now`, `fractional`, or
  `sem_ver` are never memoized. `Logic` gains a public
  `cse_slot_count()` accessor reporting how many memo slots the
  compiler assigned. The `macro/checkout-40` benchmark (which
  recomputes its subtotal map+reduce in 8 places) drops ~2.9x.
- **Python: PEP 561 type stubs in every wheel.** `datalogic-py` ships
  `datalogic_py/__init__.pyi` plus the `py.typed` marker covering the
  full surface (`apply`, `Engine`, `Rule`, `Session`, `DataHandle`,
  batch errors, the exception hierarchy, `__version__`), guarded
  against drift by `mypy.stubtest` in CI and a wheel-content check in
  the release matrix. PyPI listing gains the `Typing :: Typed`
  classifier.

### Performance

- `reduce(map(...))` pipelines fuse into a single pass: the fold runs
  over the map's input instead of materializing the
  intermediate array in the arena. Results are bit-identical (the
  fused loop composes the same representation-choice primitives as the
  unfused pipeline); non-numeric shapes bail to the general flow.
  Together with CSE, the `macro/checkout-40` cross-library matrix row
  improved 2.8x over the 5.0.1 capture (9.5 µs → 3.3 µs) with per-eval
  arena usage down from 31.9 KB to under 2 KB.
- The reduce arithmetic fold and the strict-eq filter fast path adopt
  the hinted `FieldCursor` field-lookup pattern from the map fast
  paths.
- datavalue 0.2.3's buffered, heap-free number emit: parse-eval-
  serialize round trips improve ~3–8% on serialize-heavy workloads;
  evaluation-only paths are flat.

### Fixed

- Whole floats outside i64's exactly-representable range stringify via
  shortest round-trip formatting: `1e300` now prints as `"1e300"`
  instead of a saturated `"9223372036854775807.0"` (matching
  serde_json). The `datavalue` dependency floor moves to 0.2.3.
- Removed the unsound numeric-string precoercion optimizer pass:
  folded and unfolded evaluation disagreed on arithmetic
  over numeric strings with values beyond 2^53 (a string operand keeps
  arithmetic in f64 space while a rewritten number literal takes the
  exact-integer paths). Rules with fully-static numeric-string
  arithmetic still constant-fold, through the real engine evaluator.
- `reduce` arithmetic fast path honors operand order: fold bodies of
  the form `{"-": [current, accumulator]}` returned sign-flipped
  results versus the general path (add/multiply were unaffected by
  commutativity).
- JVM: `jackson-databind` bumped to 2.22.1 (CVE-2026-54515).

## [5.0.1] - 2026-07-07

### Changed

- **BREAKING (C ABI, in-tree consumers only): ABI v2.** `bindings/c`
  replaces the v1 contract wholesale: `(pointer, length)` UTF-8 inputs
  (no NUL terminators anywhere), status-code returns with an optional
  `datalogic_error **` out-param (the thread-local last-error block is
  deleted, and with it Go's per-call `LockOSThread`), borrowed
  session results, owned `datalogic_buf` one-shot results, and a
  custom-operator callback protocol with no cross-boundary allocator
  handoff. Wrappers assert `datalogic_abi_version() == 2` at load. The
  ABI was never published as a standalone artifact; all four in-tree
  consumers (Go, JVM, .NET, PHP) migrated in lockstep with their public
  APIs unchanged. Migration table in
  [`MIGRATION.md`](./MIGRATION.md#500--501-c-abi-v2-bindings-internal).
- **BREAKING (JVM environment): FFM replaces JNA; JDK 22+ required.**
  The Java binding now reaches the C ABI through `java.lang.foreign`
  (add `--enable-native-access=ALL-UNNAMED` on JDK 24+); the JNA
  dependency is deleted and with it the microseconds of reflective
  dispatch per call. The Java-visible API is unchanged, and the JAR's
  native-resource layout is identical. Also fixes by construction the
  latent non-ASCII corruption: JNA marshalled *argument* strings with
  the JVM default charset (results were already forced UTF-8).
- **BREAKING (WASM): errors are real
  `Error` objects.** Through 5.0.0 every `@goplasmatic/datalogic-wasm`
  API rejected with a plain JSON *string*, so `e instanceof Error` was
  `false`. APIs now throw a proper `Error` whose `name` is the error
  kind (for example `"ParseError"`), with the structured fields
  (`type`, `operator`, `node_ids`, variant extras) attached as own
  properties and the old JSON string preserved verbatim on
  `e.detailJson`. Migration snippets in
  [`bindings/wasm/README.md`](./bindings/wasm/README.md#error-handling).

### Performance

- C-family bindings: session results serialize into a reusable
  session-owned buffer and cross the boundary as borrowed bytes; the
  per-result malloc and the `datalogic_string_free` crossing are gone;
  session-less one-shots run over a pooled thread-local arena, so naive
  callers get session-grade allocation behaviour.
- Node: the object-typed entry points (`Rule.evaluate`, `Engine.eval`)
  now route JSON-string data straight into the arena parser instead of
  building an intermediate `serde_json::Value` tree (mirroring what
  `evaluateStr` and the Session methods already did).
- Python: wheels now build with fat LTO + a single codegen unit; until
  this release the binding's standalone workspace shipped with no
  release profile, losing cross-crate inlining into the core.
- Python: dict inputs and results convert via a direct walk between
  Python objects and arena values instead of the pythonize double tree
  (pythonize retained only as the exotic-shape fallback), with the
  pre-change semantics pinned by a 549-case equivalence corpus:
  2.5-3.4x faster at every payload size, and the 8 KB dict path drops
  from ~82 µs to ~24 µs, now ~3x faster than a `json.dumps` /
  `json.loads` round-trip. (The same direct-converter approach was
  built, measured, and reverted for Node: 23-31% faster
  than its serde bridge but still structurally slower than V8's
  `JSON.stringify` + one string crossing; the string path remains
  Node's fast lane, and the equivalence test stays in-tree as the gate
  for future attempts.)
- Wide-object key lookup uses an optimistic ordered probe.
- Identically-shaped ISO datetime strings compare on a byte-compare
  fast path.
- `try`/`catch` propagates thrown values through a borrowed channel and
  interns the NaN payload.
- Composite literals are pre-converted at compile time via
  self-referential cells.
- Strings render into the evaluation arena (no intermediate
  heap `String`); contiguous `slice` (step == 1) is zero-copy; hot
  numeric/flagd paths and cold error/output paths drop throwaway
  allocations; constant-fold passes early-bail before cloning arg trees.

### Fixed

- Docs honesty: the Python README's dict-conversion claim is qualified
  by payload size (the `pythonize` path wins below roughly 1 KB and
  reverses above), and the WASM README no longer claims zero-copy
  strings across the JS↔WASM boundary (both directions copy; cost
  scales with payload size).
- WASM binding: the `now` operator trapped with "time not implemented on
  this platform" (and leaked that call's arena) in every JS host, because
  the v5 rewrite dropped the v4 `wasm` opt-in for `chrono/wasmbind`. The
  binding now enables the new `wasm-clock` feature, and a
  `wasm-bindgen` regression test covers the operator.
- Benchmark harness: `datalogic-bench` was missing the `flagd` feature,
  so `flagd/*.json` suites reported ERR for the native engine column
  while the WASM column ran them.
- Four conformance suites that existed on disk but were missing from
  `tests/suites/index.json` now run in the conformance runner;
  `type.json` array cases corrected.
- Benchmark harness `suites_root` repointed at `crates/datalogic-rs`
  after the repository reorganization.
- Python binding: pyo3 / pythonize bumped to 0.29 (security advisories).

### Added

- **`ParsedData` (core)**: self-contained parse-once data handle,
  accepted by every arena-lifetime evaluation entry point at zero
  per-call conversion cost. Parsing dominates the string contract
  (70-90% of a parse-eval-serialize round trip), and this factors it
  out. **`Engine::truthy`** exposes the engine's configured truthiness
  coercion for binding use.
- **Data handles, typed results, and batch evaluation across the
  C-family bindings** (C, Go, JVM, .NET, PHP): parse a payload once
  (`datalogic_data_parse` / `DataHandle`) and evaluate many rules
  against it; typed scalar evaluations (`bool` / `i64` / `f64` /
  truthiness); and one-crossing batch shapes: one rule × N payloads
  (`evaluate_batch`) and N rules × one payload (`evaluate_many`, the
  rule-set/feature-flag shape), with per-item error reporting that
  never fails the whole call.
- **PHP FFI preload support**: an `FFI::load`-compatible header and
  `preload.php` for `opcache.preload` + `ffi.enable=preload`
  deployments; `FFI::cdef` remains the zero-config fallback.
- **In-tree boundary benchmark harness**
  (`tools/benchmark/boundary/`): one runner per runtime (Rust core, C,
  Go, JVM, .NET, PHP, Python, Node, WASM) reproducing the
  BINDINGS-OVERHEAD methodology with byte-stable checked-in workloads,
  a driver script, and a table renderer, so the per-binding overhead
  numbers are reproducible with one command instead of living outside
  the repo.
- **ABI v2 mirrors for Node, Python, and WASM**: the direct-core
  bindings gain the same tiers natively: `DataHandle` parse-once
  handles, typed session evaluations (`evaluateBool` / number / truthy;
  Python adds `evaluate_int`), and `Promise.allSettled`-shaped
  `evaluateBatch` / `evaluateMany` with per-item errors that never fail
  the call. The WASM handle keeps the payload resident in linear
  memory, so the per-call JS↔WASM copy + parse disappears (the 8 KB
  session path drops ~7.7x).
- **Node async tier**: `Rule.evaluateStrAsync(dataJson)` evaluates on
  the libuv thread pool and returns a `Promise<string>`; rejections
  carry the same structured fields as synchronous throws. Not faster
  per call; it exists for event-loop hygiene on large payloads.
- **WASM speed-profile opt-in**: `WASM_PROFILE=speed ./build.sh`
  builds `opt-level = 3` + `wasm-opt -O3`: measured 1.13-1.85x faster
  across tiers at +8.1% raw size and 1.4% *smaller* gzipped. The
  published default stays the size-optimized build.
- **`wasm-clock` feature**: opt-in JS-host clock for the `now` operator
  on `wasm32-unknown-unknown` (forwards to `chrono/wasmbind`; successor
  to the v4 `wasm` feature). Off by default so non-JS wasm runtimes
  (wasmtime, wazero, Chicory) keep loading the module (the constraint
  from [#47](https://github.com/GoPlasmatic/datalogic-rs/issues/47)),
  with a CI guard asserting the default wasm32 dependency graph stays
  free of `wasm-bindgen`/`js-sys`.
- **`Logic::is_constant`**: reports whether compilation constant-folded
  the entire rule to a literal. Complements `Logic::is_static`
  (`is_static` asks whether a rule *could* be evaluated without a data
  context; `is_constant` reports whether the compiler *did*
  reduce it; folding can fail, e.g. `{"/": [1, 0]}` stays an operator
  node so the error surfaces at evaluation time). The benchmark harness
  uses it to time folded and non-folded rules separately.
- **`EvaluationConfig::from_json_str`** (requires `serde_json`): build a
  configuration from a JSON object: an optional `"preset"` key
  (`"default"` / `"safe_arithmetic"` / `"strict"`) plus per-field
  overrides. This is the wire format the language bindings use to pass
  engine configuration across FFI boundaries through one shared parser.
  `from_json_str` returns an error for unknown keys and unknown enum
  strings.
- cargo-fuzz target over `eval_str`.
- flagd `fractional` testbed scenarios (flagd v3.1.0–v3.5.0) ported into
  the conformance suites.
- Release platform matrix evened out: Intel-mac Python wheels and Node
  prebuilds, aarch64-musl Node prebuilds.
- Runnable `examples/` for every language binding (C, Node, WASM,
  Python, Go, JVM, .NET, PHP): the same three programs (`getting-started`,
  `compile-once-evaluate-many`, `custom-operator`) with the same rule
  and data in each language, executed in CI so they cannot rot.
- `scripts/conformance-count.sh`: generates the canonical
  "N suites / M cases" statistic quoted in READMEs and release notes.
- **Signal Board redesign of the React visual debugger**
  (`@goplasmatic/datalogic-ui`): nodes are typed and coloured by the
  *return-type signal* they produce (boolean, number, string, array, and
  so on) rather than by operator category, exposed through overridable
  `--sig-*` CSS tokens scoped to `.logic-editor`. Boolean operators render
  as SVG logic-gate silhouettes (AND / OR / NOT), edges carry an explicit
  left-to-right flow direction, and the depth axis packs by real node
  widths so wide nodes no longer overlap. The React component's public
  props are unchanged.

### Removed

- **`NumericCoercionConfig::undefined_to_zero`** and its
  `with_undefined_to_zero` setter. The flag was documented as reserved
  and was never read: JSONLogic does not distinguish a missing key from
  an explicit `null`, and a missing var already coerces to `0` under the
  default `null_to_zero = true`. Removing an inert public field breaks
  code that named it: delete the field access or setter call. Behaviour
  does not change.

## [5.0.0] - 2026-05-14

v5 is a coordinated major release across the Rust core crate and every
language binding: WASM, Node, Python, C, Go, JVM, .NET, and PHP. For
step-by-step v4→v5 migration, see [MIGRATION.md](./MIGRATION.md).

### Added

- **Node-native binding** (`@goplasmatic/datalogic-node`) via napi-rs,
  shipping per-platform `.node` prebuilds. WASM is now positioned for
  browser/edge; Node services should prefer the native binding.
- **Python binding** (`datalogic-py`) via pyo3 + maturin, with abi3-py310
  wheels across Linux (gnu/musl, x86_64/aarch64), macOS, and Windows.
- **C ABI crate** (`bindings/c`) via cbindgen, exposed as a static and
  shared library consumed in-tree by the Go / JVM / .NET / PHP bindings.
- **Go binding** (`datalogic-go`) over the C ABI, with a synthetic
  `bindings/go/v*` tag published by the release pipeline.
- **JVM binding** (`io.github.goplasmatic:datalogic`) via JNA over the
  shared C cdylib, packaged for Maven Central. *(Correction 2026-07-03:
  the Maven Central publish leg did not run for 5.0.0; the group had no
  published artifacts. The first Maven Central release ships with the
  next tag; until then, build from source per `bindings/jvm/README.md`.)*
- **.NET binding** (`Goplasmatic.Datalogic`) via P/Invoke over the
  shared C cdylib, published to NuGet.
- **PHP binding** (`goplasmatic/datalogic`) via PHP FFI over the shared
  C cdylib; ships via a subtree split to `GoPlasmatic/datalogic-php`
  (Packagist resolves from tags). *(Correction 2026-07-03: the subtree
  split ran, but the package was not registered on packagist.org until
  2026-07-03, so `composer require` did not resolve before that date.)*
- **`flagd` Cargo feature**: opt-in OpenFeature flagd-compatible operators
  ([spec](https://flagd.dev/reference/custom-operations/)):
  - `fractional`: deterministic murmurhash3-x86-32 percentage bucketing,
    matching the canonical Go evaluator's `(hash * total_weight) >> 32`
    integer distribution. Hash implementation vendored inline (~30 LOC,
    no external dep) for portability across every target.
  - `sem_ver`: semantic-version comparison with the spec's four input
    normalizations (strip `v`/`V` prefix, pad partial versions, coerce
    numeric input, drop build metadata). Backed by the optional
    [`semver`](https://docs.rs/semver) crate.

  Both return `null` on malformed input; conformance test suites under
  `crates/datalogic-rs/tests/suites/flagd/` mirror the upstream
  [`fractional_test.go`](https://github.com/open-feature/flagd/blob/main/core/pkg/evaluator/fractional_test.go)
  and [`semver_test.go`](https://github.com/open-feature/flagd/blob/main/core/pkg/evaluator/semver_test.go).
- **Custom operator registration across every language binding**: WASM,
  Node, Python, C ABI, Go, JVM, .NET, and PHP now expose a way to
  register host-language callbacks as JSONLogic operators, with a
  uniform JSON-string in/out contract. See
  [`bindings/BINDINGS.md`](./bindings/BINDINGS.md#custom-operator-support).
- **Module-level helpers**: `datalogic_rs::eval`, `eval_str`, `eval_into`,
  and `compile`, backed by a default engine, no construction required.
- **`engine.eval_into::<T>(...)`** for typed deserialization of results.
- **`engine.compile_arc(...)`** for the cross-thread sharing pattern.
- **`with_constant_folding(false)`** builder flag for tree walkers
  (debuggers, alternate evaluators).
- **`TracedSession`** mirrors `Session` 1:1; every `eval*` returns
  `TracedRun<R>`. The C ABI surfaces a parallel
  `datalogic_traced_session_*` family so JVM / .NET / PHP / Go share
  the same session-with-trace contract.
- **`ArenaExt` trait** for ergonomic `CustomOperator` return values, plus
  a public `bumpalo` re-export.
- **`IntoLogic`** and **`FromDataValue`** traits for boundary conversion.
- Public docs site (mdBook) at `docs/`, deployed via `.github/workflows/docs.yml`.
- Cross-library benchmark matrix under `tools/benchmark/` (datalogic-rs
  vs. json-logic-* and WASM peers).
- Arena-mode evaluation dispatch: every operator now has a native
  arena variant (no legacy bridge fallbacks), structured-error
  breadcrumbs carry a node-id path, and the trace pipeline reuses
  `CompiledNode::id` instead of a side-table HashMap.

### Changed

- **Breaking: Cargo feature rename.** `compat` → `serde_json`.
- **Breaking: Engine construction is builder-only.** Replace
  `Engine::with_config(c)` with `Engine::builder().with_config(c).build()`,
  and `Engine::with_preserve_structure()` with
  `Engine::builder().with_templating(true).build()`.
- **Breaking: feature rename.** `preserve_structure` →
  `templating` (semantics unchanged).
- **Breaking: one-shot evaluation API.** `engine.evaluate_json(rule, data) -> Value`
  is replaced by `engine.eval_str(rule, data) -> String` (JSON in/out)
  or `engine.eval_into::<T>(rule, data)` (typed).
- **Breaking: value-boundary evaluation.** `engine.evaluate_owned(&logic, value)` →
  `engine.eval_into::<serde_json::Value, _, _>(rule, &value)`.
- **Breaking: compile from `&Value`.** `engine.compile_serde_value(&v)` →
  `engine.compile(&v)` via the `IntoLogic` trait (requires `serde_json` feature).
- **Breaking: trace API.** `engine.evaluate_json_with_trace(...)` →
  `engine.trace().eval_str(...)`, returning `TracedRun<R>`.
- **Breaking: custom operator surface.** `ArenaOperator` →
  `CustomOperator`; context type `&mut ContextStack<'a>` →
  `&mut EvalContext<'_, 'a>`.
- **Breaking: npm package rename.** WASM is now published as
  `@goplasmatic/datalogic-wasm` (was `@goplasmatic/datalogic`). Node
  consumers should switch to `@goplasmatic/datalogic-node`.
- Errors surface structured `operator` / `node_ids` / `kind` getters;
  `resolve_path(&compiled)` returns root→leaf `PathStep`s.
- `EvaluationConfig` and `NumericCoercionConfig` are now `#[non_exhaustive]`.
- `PathStep` is `#[non_exhaustive]` and implements `Deserialize`.
- MSRV: Rust 1.85 (edition 2024).
- Monorepo layout flattened to `crates/` (Rust core), `bindings/` (one
  folder per language wrapper), `ui/` (React debugger), and `tools/`
  (dev-only). See [ARCHITECTURE.md](./ARCHITECTURE.md).
- Release pipeline split into an orchestrator (`release.yml`) plus
  per-binding `workflow_call` files; coordinated by a single `v*` tag
  with strict pre-publish version-drift validation.

### Removed

- **Breaking: `compat` feature and the `LegacyApi` trait.** No
  deprecated v4 shims remain in the v5 crate; rewrites are mechanical
  per [MIGRATION.md](./MIGRATION.md).
- **Breaking: `data_to_json_string` helper.** Use `datavalue::Display`
  (`.to_string()`) instead.
- **Breaking: `EvaluationConfig::new()`** constructor (use the fluent
  setters / `Default`).

### Migration

See [MIGRATION.md](./MIGRATION.md) for the authoritative v4→v5 cookbook,
including a 60-second checklist, method-by-method translations,
side-by-side patterns, and structural-error consumer recipes.

## [4.0.21] - 2026-04-11

### Fixed

- UI type declarations regenerated to match the published library
  surface; resolves consumer TypeScript build errors against
  `@goplasmatic/datalogic-ui`.

## [4.0.20] - 2026-04-11

### Added

- First CI and release workflows for the v4 line
  (`.github/workflows/ci.yml`, `.github/workflows/release.yml`).

### Changed

- Reduced code duplication across operator implementations and
  trimmed unused dependencies in the core crate.

### Fixed

- UI: resolved edge-crossing artefacts and trace-matching mismatches
  in the visual debugger.
- UI: dropped `vite-plugin-top-level-await` for Vite 8 compatibility.
- Clippy + TypeScript lint cleanups across the workspace.

### Security

- UI dev deps: patched `picomatch` and `brace-expansion` advisories.

## [4.0.19] - 2026-03-12

### Added

- Compilation pipeline restructured into a modular, multi-pass
  optimisation flow (constant-folding etc.) on top of the
  `CompiledNode` IR.

### Changed

- Removed the unused `Optimized(OptimizedNode)` variant from the
  compiled-node enum and trimmed the surrounding match arms.
- Evaluation hot-path tuning: more aggressive `#[inline]` placement
  and enum-size reductions for cache-line wins.

### Fixed

- WASM target: dropped the unconditional `chrono`/`wasmbind` dep so
  consumers compiling for non-browser wasm32 targets build cleanly
  (PR [#48](https://github.com/GoPlasmatic/datalogic-rs/pull/48),
  thanks @aepfli).
- UI: trace child matching now uses deep equality, fixing mismatches
  when `BTreeMap` key ordering diverged between runs.
- UI: CSS imports moved into components so the library build's
  tree-shaker doesn't drop them.

### Security

- Bumped UI dev dependencies to clear `npm audit` findings.

## [4.0.18] - 2026-02-06

### Added

- **`switch` / `match` operator** for pattern-matching style control
  flow (replaces deeply nested `if` chains).
- UI: visual support for rendering `switch`/`match` nodes in the
  debugger.

### Changed

- Compile-time specialisation for hot operators plus fast paths for
  quantifiers (`all`/`some`/`none`), `reduce`, `map`, `try`/`throw`,
  and datetime parsing.
- New invariant-evaluation helper used by `slice`, `cat`, `length`,
  and `min`/`max`.
- Eliminated redundant datetime / duration parsing in comparisons;
  improved comparison heuristics.
- Removed an unnecessary `LazyLock` from NaN error construction.

## [4.0.15] - 2026-02-04

### Added

- Dedicated `CompiledVar` and `CompiledExists` node variants with
  matching evaluation + tracing paths (faster than the generic
  operator dispatch they replace).

### Changed

- **Eval hot path is ~23% faster** in the bundled benchmarks via
  fewer clones, dedicated context-frame fields for `reduce`, and
  `Cow`-based intermediate values.
- Replaced the `BTreeMap`-backed reduce context frame with explicit
  fields (`accumulator`, `current`).
- Removed the `SmallVec` dependency; array nodes use `Vec`.
- Operator modules consolidated; duplicated comparison logic
  deduplicated.
- Moved `val` datetime / duration property access out of the val
  fast path and optimised val compilation.
- Bumped `regex` to 1.12.

### Fixed

- Numeric and string comparison fast paths corrected for edge cases
  around mixed types.

## [4.0.14] - 2026-02-02

### Added

- UI: operator catalog panel with category icons + colour coding.
- UI: URL sharing for rules + data ("share a debug session").
- UI: visual editor mode with properties panel + context menus, plus
  per-argument type selection.
- UI: error visualisation in the debugger trace.
- UI: mobile-friendly responsive layout (iPad + phone).
- UI: `componentMode` prop to toggle the mode selector visibility.
- UI: namespaced CSS classes with a `dl-` prefix and a theme system
  (v4.0.13 internal cut).

### Changed

- UI: rebranded from "DataLogic Debugger" to **DataLogic Studio**.
- UI: modularised debugger context, trace utilities, and editor
  architecture; unified node components.
- Core: simplified `throw` / `try` operator implementations.

### Fixed

- UI: focus loss during edits, expression sync on deletion, desktop
  accordion regression, mobile properties-panel positioning,
  toolbar/menu issues on iPad, `if`/`else` trace matching and
  structure-node collapse, filter example using `val`.
- UI: read-only mode no longer mounts `EditorProvider`.

### Removed

- UI: deprecated props, unused CSS, stale public assets and manifest
  reference.

## [4.0.9] - 2026-01-24

### Added

- Crate packaging excludes the `ui/` tree and npm files so cargo
  package payloads stay lean.

### Fixed

- UI: debugger and structure-node edge regressions.
- Docs: corrected datetime operator examples.

## [4.0.8] - 2026-01-24

### Added

- **React visual debugger** (`@goplasmatic/datalogic-ui`) and an
  initial monorepo layout housing the UI alongside the core crate.
- UI: human-readable operator titles in the logic editor.

### Changed

- Renamed the `datalogic-wasm/` directory to `wasm/` and tightened
  the WASM build profile.
- Docs modularised into JS / React sections, plus a link to the
  full-page visual debugger from the playground.

### Fixed

- WASM: `now` datetime operator wired through to the JS surface.
- Playground URLs updated from the legacy `datalogic-ui` repo.
- Docs workflow: corrected the `rust-toolchain` action name.
- pnpm version removed from CI so the `packageManager` field in
  `package.json` is authoritative.

## [4.0.7] - 2026-01-23

### Added

- **Execution tracing** for step-by-step debugging, exposed both in
  the Rust API and the WASM surface.
- WASM published to **npm** with CDN-friendly loading paths.
- WASM `preserve_structure` parameter on the JS entry points.

### Changed

- Playground updated to consume WASM 4.0.7 with the new
  `preserve_structure` flag.

### Removed

- Dropped the "execution-trace proposal" draft now that the feature
  has landed.

## [4.0.5] - 2026-01-09

### Added

- **WebAssembly bindings** as a first-class binding target, with
  optimised dependency tree.
- **mdBook documentation** at `docs/` with GitHub Pages deployment.
- **Custom operators** support that interoperates with
  `preserve_structure` mode (PR
  [#44](https://github.com/GoPlasmatic/datalogic-rs/pull/44),
  thanks @ngerakines).
- Documentation set + worked examples.

### Changed

- Context stack simplified; operator implementations trimmed.
- Bumped `regex` to 1.12.2.

## [4.0.4] - 2025-10-03

### Added

- **`EvaluationConfig`** for tuning evaluator behaviour
  (numeric coercion, undefined handling, etc.).

### Changed

- Context-metadata keys and value-access paths optimised.
- `access_path_ref` refactored to use let-chains for cleaner nested
  matching.

## [4.0.3] - 2025-09-18

### Fixed

- `val` operator: numeric indices with level access (e.g. nested
  index lookups in scoped contexts) now resolve correctly.

## [4.0.2] - 2025-09-18

### Fixed

- `reduce` operator: nested properties whose parent key was a numeric
  string no longer mis-resolve.

## [4.0.1] - 2025-09-14

### Changed

- Dependency-version maintenance bump.

## [4.0.0] - 2025-09-14

Major architecture overhaul ("v4 redesign"). The evaluator is now
built around a pre-compiled `CompiledNode` IR with an `OpCode` enum
dispatch, replacing the v3 walk-the-`Value` evaluator. See
[MIGRATION.md](./MIGRATION.md) for v3→v4 movement (and the v4→v5
section for the subsequent migration).

### Added

- **Pre-compilation pipeline**: `OpCode` enum + `CompiledNode` IR,
  static logic pre-compilation, and an inline-function dispatch
  layer.
- **Operator surface (comparison, arithmetic, type, string,
  datetime, duration, control-flow)** all rebuilt on the new IR with
  overflow-safe semantics.
- **`exists` operator** plus fixes to `array` / `val` operators
  around it.
- **`length` operator** for strings and arrays.
- **`sort` and `slice` operators**.
- **`try` / `throw` operators** for error handling.
- **`now` operator** returning the current datetime.
- **Thread safety** with `Arc`-backed root data
  on the context stack.

### Changed

- Eliminated `node_to_value` conversions; everything operates on
  `CompiledNode` end-to-end.
- Consolidated common operator logic into shared helper modules and
  deduplicated comparison code.
- Removed the v3 hash-caching system after profiling showed it was
  no longer load-bearing.
- Datetime overflow protection switched to saturation semantics for
  arithmetic; overflow protection extended to all numeric operators.
- Structured-object handling in the fast evaluator hardened.
- Duration checks reordered ahead of generic object checks in
  comparison operators (fixes mis-typed comparisons).

### Fixed

- `merge` operator: null values handled correctly.
- Numerous compile-time and doc-test regressions surfaced by the
  rewrite.

### Removed

- Arena-allocation layer from the v3 design (the v4 evaluator no
  longer needed it; arena evaluation was reintroduced as an
  optional dispatch mode in v5).
- Hash-caching layer (see above).

[5.9.0]: https://github.com/GoPlasmatic/datalogic-rs/compare/v5.8.2...v5.9.0
[5.8.2]: https://github.com/GoPlasmatic/datalogic-rs/compare/v5.8.1...v5.8.2
[5.8.1]: https://github.com/GoPlasmatic/datalogic-rs/compare/v5.8.0...v5.8.1
[5.8.0]: https://github.com/GoPlasmatic/datalogic-rs/compare/v5.7.1...v5.8.0
[5.7.1]: https://github.com/GoPlasmatic/datalogic-rs/compare/v5.7.0...v5.7.1
[5.7.0]: https://github.com/GoPlasmatic/datalogic-rs/compare/v5.6.0...v5.7.0
[5.6.0]: https://github.com/GoPlasmatic/datalogic-rs/compare/v5.5.0...v5.6.0
[5.5.0]: https://github.com/GoPlasmatic/datalogic-rs/compare/v5.4.0...v5.5.0
[5.4.0]: https://github.com/GoPlasmatic/datalogic-rs/compare/v5.3.0...v5.4.0
[5.3.0]: https://github.com/GoPlasmatic/datalogic-rs/compare/v5.2.0...v5.3.0
[5.2.0]: https://github.com/GoPlasmatic/datalogic-rs/compare/v5.1.1...v5.2.0
[5.1.1]: https://github.com/GoPlasmatic/datalogic-rs/compare/v5.1.0...v5.1.1
[5.1.0]: https://github.com/GoPlasmatic/datalogic-rs/compare/v5.0.1...v5.1.0
[5.0.1]: https://github.com/GoPlasmatic/datalogic-rs/compare/v5.0.0...v5.0.1
[5.0.0]: https://github.com/GoPlasmatic/datalogic-rs/compare/v4.0.21...v5.0.0
[4.0.21]: https://github.com/GoPlasmatic/datalogic-rs/releases/tag/v4.0.21
[4.0.20]: https://github.com/GoPlasmatic/datalogic-rs/releases/tag/v4.0.20
[4.0.19]: https://github.com/GoPlasmatic/datalogic-rs/releases/tag/v4.0.19
[4.0.18]: https://github.com/GoPlasmatic/datalogic-rs/releases/tag/v4.0.18
[4.0.15]: https://github.com/GoPlasmatic/datalogic-rs/releases/tag/v4.0.15
[4.0.14]: https://github.com/GoPlasmatic/datalogic-rs/releases/tag/v4.0.14
[4.0.9]: https://github.com/GoPlasmatic/datalogic-rs/releases/tag/v4.0.9
[4.0.8]: https://github.com/GoPlasmatic/datalogic-rs/releases/tag/v4.0.8
[4.0.7]: https://github.com/GoPlasmatic/datalogic-rs/releases/tag/v4.0.7
[4.0.5]: https://github.com/GoPlasmatic/datalogic-rs/releases/tag/v4.0.5
[4.0.4]: https://github.com/GoPlasmatic/datalogic-rs/releases/tag/v4.0.4
[4.0.3]: https://github.com/GoPlasmatic/datalogic-rs/releases/tag/v4.0.3
[4.0.2]: https://github.com/GoPlasmatic/datalogic-rs/releases/tag/v4.0.2
[4.0.1]: https://github.com/GoPlasmatic/datalogic-rs/releases/tag/v4.0.1
[4.0.0]: https://github.com/GoPlasmatic/datalogic-rs/releases/tag/v4.0.0

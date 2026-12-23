# Migrating to datalogic-rs v5

v5 is a clean break from v4. There is **no `compat` feature**, no
`LegacyApi` trait, and no deprecated method shims inside the v5 crate.
Callers upgrading from v4 rewrite their call sites following this guide. The
rewrites are mechanical and 1:1.

If you are still on v4 and not ready to migrate, stay on the latest
4.x release (`v5` does not support a side-by-side compatibility mode). For user-facing documentation see the [Documentation book](./docs/src/migration.md), for architecture details see [ARCHITECTURE.md](./ARCHITECTURE.md), and for full release notes see [CHANGELOG.md](./CHANGELOG.md).

## 5.9 → 5.10: chrono types leave the Rust API

Only Rust code that reaches into datetime values is affected. Rules, results
and every other language binding stay the same.

`datalogic_rs::datavalue` is now `datavalue-rs` 0.4, whose datetime values no
longer wrap chrono types:

| Before | After |
|--------|-------|
| `dt.dt.timestamp()` | `dt.unix_seconds()` |
| `dt.dt.timestamp_subsec_nanos()` | `dt.subsec_nanos()` |
| `DataDateTime { dt, original_offset }` | `DataDateTime::from_unix(secs, nanos, original_offset)` |
| `dur.0.num_seconds()` | `dur.whole_seconds()` |
| `DataDuration(chrono::Duration::seconds(n))` | `DataDuration::from_seconds(n)` |

If you still use chrono, `chrono::DateTime::from_timestamp(dt.unix_seconds(),
dt.subsec_nanos())` converts a value.

## 5.8 → 5.9: metered reports and Rust 1.98 MSRV

Code written against 5.8 compiles against 5.9.0 unchanged.

- **Rust MSRV is now 1.98+** (inherited from `datavalue-rs` 0.3). Update your toolchain with `rustup update stable`.
- **Metered evaluation reports (additive)**:
  - Rust (`budget` feature): `Engine::evaluate_metered_report` and `Session::eval_metered_report` return `MeteredReport<T>` (`value`, `used`, `limit`), and `Error::ops_used()` reports the operations consumed before a runtime error.
  - Every language binding (`Node.js`, `WASM`, `Python`, `Go`, `JVM`, `.NET`, `PHP`) now exposes `evaluateMetered` / `evaluate_metered` on `Session`, returning the result alongside `{ used, limit }` (and attaching `opsUsed` / `ops_used` to `BudgetExceeded` errors). See the [Operation Budget guide](./docs/src/advanced/operation-budget.md).

## 5.0.0 → 5.0.1: C ABI v2 (bindings-internal)

5.0.1 replaces the C ABI (`bindings/c`) wholesale with ABI v2. If you use
any language binding through its package manager (npm, PyPI, NuGet, Go
modules, Maven, Packagist), **nothing changes for you**: the wrapper
APIs are source-compatible and only gain new surface (parse-once data
handles, batch evaluation, typed results). Two environmental notes:

- **JVM**: the binding now runs on `java.lang.foreign` (JDK **22+**
  required; the JNA dependency is gone). On JDK 24+ add
  `--enable-native-access=ALL-UNNAMED` to permit restricted native
  access without warnings.
- **PHP**: a preloadable FFI header is now available for
  `opcache.preload` + `ffi.enable=preload` deployments; `FFI::cdef`
  remains the zero-config default.

If your code calls `bindings/c` itself (it is not published to a
package registry), the v1 symbols are gone. Assert
`datalogic_abi_version() == 2` at load, then migrate:

| v1 | v2 |
|---|---|
| NUL-terminated `char*` inputs | `(const uint8_t *, size_t)` UTF-8 byte ranges |
| `char*` returns + `datalogic_string_free` | sessions return borrowed `(ptr, len)` valid until the next call on that session; one-shots fill an owned `datalogic_buf`, released via `datalogic_buf_free` |
| `NULL` return + thread-local `datalogic_last_error_*` block | `datalogic_status` return + optional `datalogic_error **` out-param; read `datalogic_error_status/_message/_tag/_operator/_path_json`, then `datalogic_error_free` |
| `datalogic_last_error_clear` | deleted; there is no thread-local state |
| operator callback returns a `malloc`'d string the binding frees | callback writes via `datalogic_op_result_set_json` / `_set_error` and returns `0`/non-zero; no allocator crosses the boundary |
| (none) | new surface: `datalogic_abi_version`, `datalogic_data_parse/_free/_allocated_bytes`, `datalogic_rule_evaluate_data`, `datalogic_session_evaluate_data/_bool/_i64/_f64/_truthy/_batch/_many` |

Full contract: [`bindings/c/README.md`](./bindings/c/README.md) and the
generated [`bindings/c/include/datalogic.h`](./bindings/c/include/datalogic.h).

## 5.5.0 → 5.6.0: `val` scope levels

5.6.0 fixes [#74](https://github.com/GoPlasmatic/datalogic-rs/issues/74):
inside nested iterators, no `val` form could reach the enclosing iterator's
element or its index. Fixing it changes what a level marker resolves to.

**If every `val` level in your rules sits inside a single iterator, data
addressing does not move**: `[[1], "field"]` and every higher level still
read the root, and `[[1], "index"]` / `[[1], "key"]` are unchanged. Levels
only move when a level marker of 1 or more sits inside **two or more nested
frames**, where it used to collapse to the root.

Four *shapes* do change at any depth, single iterator and no iterator
included; they are the last four rows of the table below. Check for them
before you conclude a shallow rule is unaffected.

Levels now come in pairs, matching the chain of the reference implementation:
a data read climbs `ceil(N / 2)` frames, and `index` / `key` read the
metadata of the frame `N / 2` frames up (odd levels only).

| where | before | after |
|---|---|---|
| `[[1], "f"]` in a nested iterator | current element's `f` | **enclosing** element's `f` |
| `[[2], "f"]` in a nested iterator | root's `f` | **enclosing** element's `f` |
| `[[3], "index"]` in a nested iterator | innermost index | **enclosing** index |
| `[[4], "f"]` two frames deep | root's `f` | root's `f` (unchanged) |
| `[[2], "index"]` anywhere | innermost index | field named `index` on that frame |
| `[[N], "index"]` where no frame is that far out | field named `index` | `null` |
| `{"val": [[N]]}` (no path), `var` included | lookup of the key `"N"` | the frame itself |
| `{"val": [[0, 1]]}`, any marker with a tail | level 0, tail dropped | a path chain: index 0, then 1 |
| `{"val": ["a", 0]}` on an object | `null` | the key `"0"`, as `{"val": 0}` always did |

**Read this one carefully: a `reduce` body and a `try` catch arm are frames
too.** They consume a level exactly like a `map` body, so

```json
{ "map": [{ "val": "rows" },
          { "try": [ <risky>, { "val": [[2], "fallback"] } ] }] }
```

now reads `fallback` from the **row**, not from the root. The same rule
outside any iterator is unaffected. To reach the root regardless of nesting,
count the frames (`[[2 * frames]]`) or use a level well past them, which
still clamps to the root.

To find affected rules, grep for a level marker of 1 or more and check
whether it sits inside more than one frame:

```bash
grep -rE '"(val|var)"\s*:\s*\[\s*\[\s*-?[1-9]' <your rules>
```

Then grep for the shapes that move at any depth: a bare marker, a marker
with a tail, and `index` / `key` at an even level:

```bash
grep -rE '"(val|var)"\s*:\s*\[\s*\[[^]]*\]\s*\]' <your rules>  # bare marker
grep -rE '"(val|var)"\s*:\s*\[\s*\[[^]]*,' <your rules>          # marker with a tail
grep -rE '\[\s*\[\s*-?[02468]\s*\]\s*,\s*"(index|key)"' <your rules>  # even level
```

One thing did *not* change, even though the level rules changed around
it: a level is its **magnitude**. `[[-N]]` and `[[N]]` name
the same frame; negative levels have never counted from the innermost frame
outwards.

## 5.7 → 5.8: deprecations and changed results

Code written against 5.7 compiles against 5.8.0 unchanged. Some results
change where 5.7 was wrong or disagreed with itself; read this list if
you compare outputs, match on error fields, or record metered counts. The
[CHANGELOG](./CHANGELOG.md) has the full set of fixes.

**Deprecated, removed in 6.0** (JavaScript bindings only):

| Deprecated | Use instead |
|---|---|
| WASM `evaluate(logic, data, templating)` | `new Engine({ templating }).evalStr(logic, data)` |
| WASM `evaluateWithTrace(logic, data, templating)` | `new Engine({ templating }).evaluateWithTrace(logic, data)` |
| WASM `new CompiledRule(logic, templating)` | `new Engine({ templating }).compile(logic)`, which returns a `Rule` |
| Node and WASM `session.evaluateNumber(rule, handle)` | `session.evaluateFloat(rule, handle)`, or `evaluateInt` |

**Results that change:**

- `Error::operator` (and the serialised error's `"operator"`) names the
  innermost operator that failed, custom operators included, and plain
  and traced runs agree. 5.7 reported the root operator unless a deeper
  site set one.
- Only a single-key `{"datetime": "..."}` or `{"timestamp": "..."}`
  object is a datetime. A record that carries such a field among others
  is ordinary data, so `==`, `===`, `in` and `distinct` compare it whole
  and `type` reports `"object"`.
- Integers above 2^53 compare, divide and sort exactly in `==` (also
  against integer strings), `===`, `<` and friends, `/`, `%` and `sort`;
  5.7 rounded them through `f64`. Variadic `+` / `*` coerce numeric
  strings as the two-argument forms do.
- The strings `"NaN"`, `"inf"` and `"infinity"`, and numeric literals
  that overflow, no longer coerce to non-finite numbers: arithmetic
  applies the engine's NaN handling, `==` and `<` raise `NaN`, and `abs`,
  `ceil` and `floor` raise `InvalidArguments`.
- `NanHandling::CoerceToZero` substitutes `0`: `{"*": [2, "x", 3]}` is
  `0`, not `6`.
- `ceil` and `floor` keep results outside the `i64` range as floats
  instead of saturating.
- `lower` and `upper` apply context-sensitive Unicode case rules
  (`"ΟΔΟΣ"` lowers to `"οδος"`).
- `type` classifies strings with the datetime and duration parsers:
  `"password1"` is `"string"` (5.7 said `"duration"`), and an ISO
  datetime with an offset or none is `"datetime"`.
- `format_date` with an unknown specifier (`"%Q"`, or a
  trailing `%`) raises `InvalidArguments("Invalid date format")` instead
  of panicking.
- Tensor constructors (`zeros`, `full`, `scatter`, `rle_expand`,
  `one_hot`, `pad`) refuse more than 2^28 elements with
  `InvalidArguments`.
- `fractional` weights clamp to `i32::MAX`, as flagd's are 32-bit;
  weights within 32 bits pick the same buckets as before.
- A `reduce` accumulator may nest at most 1,024 levels; deeper is
  `InvalidArguments` (5.7 could overflow the stack and abort).
- Metered counts (`evaluate_metered`, `eval_metered`) for the iterator
  fast-path shapes rise to what the general path charges, and no longer
  depend on data types, tracing or `missing_var`.
- A rule compiled on one engine and evaluated on another with different
  settings follows the evaluating engine, including where compiling
  folded a constant.
- Where constant folding changed a rule's result, the rule now gives
  what it gives unfolded: `{"+": [{"if": [true, [1, 2], 0]}]}` is `3`
  (5.7's default engine gave `NaN`), and `{"var": {"cat": ["a", ".b"]}}`
  reads the key `"a.b"` (5.7 read `a`, then `b`).
- PHP: wrapping a native handle a second time throws
  `InvalidArgumentException`.

**New, opt-in:** `EvaluationConfig::missing_var` set to
`MissingVar::Error` (`"missing_var": "error"` in a binding's JSON config)
makes a `var` / `val` read that finds nothing raise `VariableNotFound`
naming the path. The default, `MissingVar::Null`, keeps JSONLogic's
`null`.

**C ABI** (for code that calls `bindings/c` itself): v2 gains minor
1, which adds entry points and changes none, so v2 wrappers keep
working. A wrapper that calls the new entry points checks
`datalogic_abi_minor() >= 1` at load. A custom-operator callback that
re-enters the session running it, and a builder setter called after
`datalogic_engine_builder_build`, now fail with
`DATALOGIC_STATUS_INVALID_ARG`.

## v4 → v5 in 60 seconds

Most call-site changes are mechanical 1:1 renames. The deep-dive is
below; this checklist covers the 90% case.

**Rust callers**

- Cargo feature: `compat` → `serde_json` ([details](#cargotoml))
- Engine construction is builder-only:
  `Engine::with_config(c)` → `Engine::builder().with_config(c).build()`
  ([details](#engine-construction))
- Templating: `with_preserve_structure()` →
  `builder().with_templating(true).build()`
  ([details](#engine-construction))
- One-shot: `engine.evaluate_json(rule, data) -> Value` →
  `engine.eval_str(rule, data) -> String` (JSON in/out) or
  `engine.eval_into::<T>(rule, data)` (typed)
  ([details](#evaluation))
- Compile from `&Value`: `engine.compile_serde_value(&v)` →
  `engine.compile(&v)` ([details](#compilation))
- Custom operators: `ArenaOperator` → `CustomOperator`,
  `&mut ContextStack` → `&mut EvalContext`
  ([details](#custom-operators))
- Trace: `engine.evaluate_json_with_trace(...)` →
  `engine.trace().eval_str(...)` returning `TracedRun<R>`
  ([details](#trace))

**JS / TS callers**

- npm install: `@goplasmatic/datalogic` →
  `@goplasmatic/datalogic-wasm` (browser/edge) or
  `@goplasmatic/datalogic-node` (new in v5, Node-native via napi-rs)
  ([details](#npm-package-rename-jsts-consumers-only))
- Templating flag rename: `preserve_structure` → `templating`, same
  semantics ([details](#javascript--npm-consumers))

If a v4 surface isn't covered here, search this document or
[file an issue](#if-you-get-stuck).

## Contents

- [5.9 → 5.10: chrono types leave the Rust API](#59--510-chrono-types-leave-the-rust-api)
- [5.8 → 5.9: metered reports and Rust 1.98 MSRV](#58--59-metered-reports-and-rust-198-msrv)
- [5.0.0 → 5.0.1: C ABI v2 (bindings-internal)](#500--501-c-abi-v2-bindings-internal)
- [5.5.0 → 5.6.0: `val` scope levels](#550--560-val-scope-levels)
- [5.7 → 5.8: deprecations and changed results](#57--58-deprecations-and-changed-results)
- [npm package rename (JS/TS consumers only)](#npm-package-rename-jsts-consumers-only)
- [What changed at a glance](#what-changed-at-a-glance)
- [Cargo.toml](#cargotoml)
- [Method-by-method translation](#method-by-method-translation)
  - [Engine construction](#engine-construction)
  - [Compilation](#compilation)
  - [Evaluation](#evaluation)
  - [Trace](#trace)
  - [Custom operators](#custom-operators)
- [New v5 capabilities (not in v4)](#new-v5-capabilities-not-in-v4)
- [Common patterns side-by-side](#common-patterns-side-by-side)
- [Recipe: structural-error consumers](#recipe-structural-error-consumers)
- [JavaScript / npm consumers](#javascript--npm-consumers)
- [Things that did NOT change](#things-that-did-not-change)
- [If you get stuck](#if-you-get-stuck)

## npm package rename (JS/TS consumers only)

We renamed the WASM npm package to align with the `datalogic-<lang>`
convention used by every other binding:

| v4 | v5 |
|---|---|
| `@goplasmatic/datalogic` (WASM) | **`@goplasmatic/datalogic-wasm`** |
| _(new in v5)_ | **`@goplasmatic/datalogic-node`**: native Node.js binding via napi-rs |
| `@goplasmatic/datalogic-ui` | `@goplasmatic/datalogic-ui` (unchanged) |

If you are a JS consumer:

- **Browsers, Deno, Bun, Cloudflare Workers** → switch
  `npm install @goplasmatic/datalogic` to `npm install @goplasmatic/datalogic-wasm`.
- **Node.js services** → install `@goplasmatic/datalogic-node` instead;
  it's the new native build (per-platform `.node` prebuild) and is
  faster than the WASM path for Node. The WASM package
  still works under Node if you'd rather have a single artifact across
  Node + browser.
- **React UI consumers** → no change. `@goplasmatic/datalogic-ui`
  bundles its own WASM engine.

The legacy `@goplasmatic/datalogic` name is not republished at v5; v4.x
versions remain installable for consumers not ready to move.

## What changed at a glance

| Concern                     | v4                                                   | v5                                                              |
|-----------------------------|------------------------------------------------------|-----------------------------------------------------------------|
| Feature flag for serde_json | `compat`                                             | `serde_json`                                                    |
| One-shot evaluation         | `engine.evaluate_json(rule, data) -> Value`          | `engine.eval_str(rule, data) -> String` *or* `eval_into::<T>`    |
| Value-boundary evaluation   | `engine.evaluate_owned(&logic, value) -> Value`      | `engine.eval_into::<serde_json::Value, _, _>(rule, &value) -> Value` |
| Compile from `&Value`       | `engine.compile_serde_value(&value)`                 | `engine.compile(&value)` *(via `IntoLogic`, requires `serde_json`)* |
| Construct with config       | `Engine::with_config(cfg)`                           | `Engine::builder().with_config(cfg).build()`                    |
| Templating                  | `Engine::with_preserve_structure()`                  | `Engine::builder().with_templating(true).build()`               |
| Trace one-shot              | `engine.evaluate_json_with_trace(rule, data)`        | `engine.trace().eval_str(rule, data) -> TracedRun<String>`      |
| Custom-op context type      | `&mut ContextStack<'a>`                              | `&mut EvalContext<'_, 'a>`                                      |
| `Arc<Logic>` shortcut       | (manual `Arc::new(...)`)                             | `engine.compile_arc(rule) -> Arc<Logic>`                        |
| Module-level conveniences   | none                                                 | `datalogic_rs::eval` / `eval_str` / `eval_into` / `compile`     |

## Cargo.toml

Rename the feature you depend on:

```toml
# v4
[dependencies]
datalogic-rs = { version = "4", features = ["compat"] }

# v5
[dependencies]
datalogic-rs = { version = "5", features = ["serde_json"] }
```

If you only used the JSONLogic baseline (no `serde_json::Value`,
no typed serde input/output), drop the feature:

```toml
datalogic-rs = "5"
```

The v4 `wasm` feature (JS-host clock for `now` when targeting
`wasm32-unknown-unknown`) is called `wasm-clock` in v5, and the `now`
operator itself now also needs `datetime`:

```toml
# v4
datalogic-rs = { version = "4", features = ["wasm"] }

# v5
datalogic-rs = { version = "5", features = ["datetime", "wasm-clock"] }
```

As in v4, leave it off when the module runs in a non-JS wasm runtime
(wasmtime, wazero, Chicory): the JS clock imports would fail to
instantiate there
([#47](https://github.com/GoPlasmatic/datalogic-rs/issues/47)).

## Method-by-method translation

### Engine construction

| v4                                            | v5                                                            |
|-----------------------------------------------|---------------------------------------------------------------|
| `Engine::new()`                               | `Engine::new()` *(unchanged)*                                 |
| `Engine::with_config(cfg)`                    | `Engine::builder().with_config(cfg).build()`                  |
| `Engine::with_preserve_structure()`           | `Engine::builder().with_templating(true).build()`             |
| `Engine::with_config_and_structure(c, s)`     | `Engine::builder().with_config(c).with_templating(s).build()` |

### Compilation

| v4                                       | v5                                                                |
|------------------------------------------|-------------------------------------------------------------------|
| `engine.compile(&Value)`                 | `engine.compile(&value)` *(`IntoLogic` accepts the same shape)*   |
| `engine.compile_serde_value(&Value)`     | `engine.compile(&value)` *(collapsed)*                            |
| `Arc::new(engine.compile(...)?)`         | `engine.compile_arc(...)?`                                        |

`compile` now accepts `&str`, `&String`, `&OwnedDataValue`,
`OwnedDataValue`, and `&serde_json::Value`. A typed `&T: Serialize`
input goes via `serde_json::to_value(&t)?` first.

### Evaluation

| v4                                                      | v5                                                                                          |
|---------------------------------------------------------|---------------------------------------------------------------------------------------------|
| `engine.evaluate(&logic, Arc<Value>)` → `Value`         | `engine.session().eval_into::<serde_json::Value, _>(&compiled, &*arc)` (compiled logic evaluates through a session) |
| `engine.evaluate_owned(&logic, value)`                  | `let v: serde_json::Value = engine.session().eval_into(&compiled, &value)?`                 |
| `engine.evaluate_json(rule_str, data_str)` → `Value`    | `let v: serde_json::Value = engine.eval_into(rule_str, data_str)?` *or* `engine.eval_str(...)` for String result |

The v5 `Engine::eval_into::<T>` has three generic parameters (`T`, `R`,
`D`) because it also takes the rule source; `Session::eval_into` takes a
compiled `&Logic` and so has only two (`T`, `D`). You can either annotate
the binding (`let v: T = ...`) and let inference fill in the rest, or use
turbofish placeholders: `engine.eval_into::<T, _, _>(rule, data)` and
`session.eval_into::<T, _>(&compiled, data)`.

### Trace

| v4                                                            | v5                                                              |
|---------------------------------------------------------------|-----------------------------------------------------------------|
| `engine.evaluate_json_with_trace(rule, data) -> TracedResult` | `engine.trace().eval_str(rule, data) -> TracedRun<String>`; the outer Result collapses into `TracedRun.result` |

`TracedResult` is gone. `TracedRun<R>` shape:

```rust
pub struct TracedRun<R> {
    pub result: Result<R, Error>,        // success and failure share one field
    pub steps: Vec<ExecutionStep>,
    pub expression_tree: ExpressionNode,
}
```

Migration of field accesses:

```rust
// v4
let result = engine.evaluate_json_with_trace(rule, data).unwrap();
assert!(result.error.is_none());
assert_eq!(result.result, json!(true));

// v5: string result
let run = engine.trace().eval_str(rule, data);
assert_eq!(run.result.unwrap(), "true");

// v5: typed value result
let run: TracedRun<serde_json::Value> = engine.trace().eval_into(rule, data);
assert_eq!(run.result.unwrap(), json!(true));

// v5: error case
let run = engine.trace().eval_str(bad_rule, data);
let err = run.result.unwrap_err();
assert_eq!(err.operator(), Some("throw"));
```

### Custom operators

The **method body** is unchanged. `ArenaOperator` becomes `CustomOperator`,
`evaluate_arena` becomes `evaluate`, and the context parameter type
changes to `EvalContext`:

```rust
// v4
use datalogic_rs::compat::{ArenaOperator, ArenaContextStack};

impl ArenaOperator for Double {
    fn evaluate_arena<'a>(
        &self,
        args: &[&'a DataValue<'a>],
        _ctx: &mut ArenaContextStack<'a>,
        arena: &'a Bump,
    ) -> Result<&'a DataValue<'a>> {
        let n = args[0].as_f64().unwrap_or(0.0);
        Ok(arena.alloc(DataValue::from_f64(n * 2.0)))
    }
}

// v5
use datalogic_rs::{CustomOperator, operator::EvalContext};

impl CustomOperator for Double {
    fn evaluate<'a>(
        &self,
        args: &[&'a DataValue<'a>],
        _ctx: &mut EvalContext<'_, 'a>,
        arena: &'a Bump,
    ) -> Result<&'a DataValue<'a>> {
        let n = args[0].as_f64().unwrap_or(0.0);
        Ok(arena.alloc(DataValue::from_f64(n * 2.0)))
    }
}
```

`EvalContext` exposes the same observations that were public on
`ContextStack` (`root_input`, `depth`). Code that reached into
`ContextStack`'s private internals was already unsupported and has no
v5 path; open an issue if you have a use case.

Registration is unchanged: `Engine::builder().add_operator("double", Double).build()`.

## New v5 capabilities (not in v4)

You don't need these to migrate:

- **Module-level helpers.** `datalogic_rs::eval`, `eval_str`, `eval_into`,
  `compile`, backed by a default engine, no construction required.
- **Owned and typed result paths.** `engine.eval(...) -> OwnedDataValue`
  for raw owned, `engine.eval_into::<MyStruct, _, _>(...)` for typed.
- **`compile_arc`** for the cross-thread sharing pattern.
- **`with_constant_folding(false)`** on the builder for callers that
  walk the compiled tree (debuggers, alternate evaluators).
- **`TracedSession` returns the same result shapes as `Session`**:
  `eval`, `eval_str`, `eval_into`, `eval_borrowed` all return
  `TracedRun<R>` with the `R` that `Session` would return. The inputs
  differ: `eval_str` / `eval_into` take a rule source (`IntoLogic`) and
  compile it with folding disabled, `eval` takes `&Logic` plus an
  `OwnedInput`, and `eval_borrowed` takes `&Logic`, an `EvalInput`, and a
  caller-owned `&Bump`. There is no session-owned arena: each owned call
  allocates a fresh `Bump`.
- **Rule checks and facts (since 5.8).** `Engine::check` and
  `compile_checked` report every problem in a rule before it runs, with
  a JSON Pointer each; `Logic::facts` lists the data paths a rule reads;
  `Engine::operators` describes every built-in.

## Common patterns side-by-side

### One-shot evaluation

```rust
// v4
let engine = Engine::new();
let result: serde_json::Value = engine.evaluate_json(rule, data)?;

// v5: JSON in/out
let result: String = datalogic_rs::eval_str(rule, data)?;

// v5: typed in/out
#[derive(Deserialize)]
struct Decision { passed: bool }
let result: Decision = datalogic_rs::eval_into(rule, data)?;
```

### Compile once, evaluate many

```rust
// v4
let engine = Engine::new();
let compiled = engine.compile(&rule_value)?;     // Arc<Logic>
for record in stream {
    let r = engine.evaluate_owned(&compiled, record)?;
    // ...
}

// v5
let engine = Engine::new();
let compiled = engine.compile(rule_str)?;        // Logic
let mut session = engine.session();
for record in stream {
    let r: serde_json::Value =
        session.eval_into(&compiled, &record)?;
    session.reset();
    // ...
}
```

### Cross-thread sharing

```rust
// v4
let engine = Engine::new();
let compiled = engine.compile(&rule)?;           // already Arc<Logic>
let c2 = Arc::clone(&compiled);
std::thread::spawn(move || { /* use c2 */ });

// v5
let engine = Engine::new();
let compiled = engine.compile_arc(rule_str)?;    // Arc<Logic>
let c2 = Arc::clone(&compiled);
std::thread::spawn(move || { /* use c2 */ });
```

### Hot loop with zero-copy results

```rust
// v5 only; v4 had no exposed arena tier
use bumpalo::Bump;

let engine = Engine::new();
let compiled = engine.compile(rule_str)?;
let mut arena = Bump::new();
for input in stream {
    let result = engine.evaluate(&compiled, input, &arena)?;
    // ... use `result: &DataValue<'_>` while `arena` is alive
    arena.reset();
}
```

## Recipe: structural-error consumers

`Error` already carried `operator`/`path` in late 4.x; v5 makes that
the only path:

```rust
// v5
match engine.eval_str(rule, data) {
    Ok(json) => println!("ok: {json}"),
    Err(e) => {
        eprintln!("op: {:?}", e.operator());
        eprintln!("kind: {:?}", &e.kind);
        // For a JSONLogic-style path of node ids:
        eprintln!("node ids (leaf→root): {:?}", e.node_ids());
        // Resolve to structured PathSteps (root→leaf):
        if let Ok(compiled) = engine.compile(rule) {
            eprintln!("path: {:#?}", e.resolve_path(&compiled));
        }
    }
}
```

## JavaScript / npm consumers

The `@goplasmatic/datalogic-wasm` (WASM) and `@goplasmatic/datalogic-ui`
(React) packages share the v5 cutover. The `preserve_structure` flag is
called `templating`, as in the Rust core, and on the WASM side it moves
onto an `Engine`:

| v4 JS surface                                | v5 JS surface                                      |
|----------------------------------------------|----------------------------------------------------|
| `evaluate(logic, data, preserve_structure)`  | `new Engine({ templating }).evalStr(logic, data)`  |
| `new CompiledRule(logic, preserve_structure)`| `new Engine({ templating }).compile(logic)`        |
| `<DataLogicEditor preserveStructure={…} />`  | `<DataLogicEditor templating={…} />`               |
| `onPreserveStructureChange={…}`              | `onTemplatingChange={…}`                           |

5.x also keeps `evaluate(logic, data, templating)` and
`new CompiledRule(logic, templating)`, the v4 shapes with the flag
renamed. They are deprecated since 5.8.0 and removed in 6.0, so migrate
straight to the `Engine` forms. Build the engine once and reuse it.

The flag's semantics are unchanged: `true` enables templating mode,
where multi-key objects compile to output-shaping templates with
embedded JSONLogic.

## Things that did NOT change

- Operator semantics at the 5.0 cut (every JSONLogic operator behaved
  the same). Later 5.x releases fixed edge cases; see the 5.6 and 5.8
  sections above.
- `EvaluationConfig`'s v4 fields, defaults and presets (`safe_arithmetic`,
  `strict`). Fields added in 5.x (`ops_budget`, `missing_var`) default to
  the v4 behaviour.
- `DataValue` / `OwnedDataValue` shape and accessors.
- `Error::kind` (a public field) and its `ErrorKind` variants,
  error-recovery behaviour, structured error metadata.
- `PathStep` shape.
- The two-phase compile/evaluate model and arena-allocated dispatch.

## If you get stuck

- The renames are 1:1; search-and-replace covers ~90% of call sites.
- For typed `eval_into`, prefer annotating the result binding
  (`let result: MyType = engine.eval_into(rule, data)?`) over
  turbofishing all three generic parameters.
- If a v4 method shape has no listed translation, file an issue and
  we'll add it here.

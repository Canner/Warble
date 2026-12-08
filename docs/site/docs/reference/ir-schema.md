---
title: "IR schema"
description: "The Warble IR compile contract — the language-neutral seam every back-end consumes."
---

<!-- @generated from docs/spec/ir-schema.md by scripts/gen-reference.mjs — do not edit; edit the spec and re-run `npm run gen:reference` -->

The IR is the **language-neutral seam** between the Warble front-end (`warble compile`) and any
back-end. The v1 reference back-end is the Claude Code CLI target (`warble dispatch`, Rust); other
runtimes are other thin back-ends. Both sides depend only on this document — not on each other's
internals.

`warble compile <project-dir> -o ir.json` reads a Warble project (profile + components +
context binding) and emits **one** IR JSON document with `"warble_ir_version": "0.9"` — the
current, live contract the compiler emits today. (Earlier drafts of this doc kept the per-step-tier
shape in a separate "v0.2 (proposed)" section; that has been folded into the contract below now
that it is implemented and wired into the built core/dispatcher.) The shape below is what the
dispatcher consumes.

## Context absence in 0.9

A profile with no context emits `"context_binding": null` at the root and on every component.
Null means **no bound context**, not an external layer, an empty dataset, or a checked schema.
No `resolved` facts are emitted. Context requirements, predicates and project placeholders
require an explicit binding and fail compilation when it is absent. Runtime-injected parameters
are not context requirements; their support is checked by the target.
Root and component bindings must agree on absence; mixed null/object bindings are invalid.

The native Claude Code headless/interactive file targets support a narrow context-free shape:
a single-step analytical skill per component, one-shot trigger, locked read-only guardrail,
LLM capabilities only, no semantic requirements, runtime-injected parameters, borrowed actions,
conditional/component calls or output effects. Other shapes and targets must reject before producing executable artifacts.
No data-context or tool-result preamble is injected for this shape. This does not add a runner.

This is a versioned shape change: new readers accept 0.9 only, and old 0.8 readers reject 0.9.
Recompile existing profiles and regenerate target artifacts together with upgraded readers.
Existing explicit bindings and authored data profiles retain their behavior; their IR version
changes. Inline versus extracted authoring does not appear in IR.

> **Composition boundary:** v0.8 adds the resolved `components[].entrypoint` and optional
> `llm_calls[].component_calls` facets specified by
> [`component-composition`](/reference/component-composition). Every shipped reader retains them. The
> Agent SDK and composed Codex local orchestrate targets realize narrow slices with dispatcher-owned
> isolated child runs and their documented runtime budgets; unsupported shapes and other targets preflight wall-hit instead of
> dropping or inlining an edge.

> Scope note (v0.3+): context binding is **fine-grained**. The host injects a `ContextLoader`
> selected for the binding kind, and the compiler **evaluates** every `context_precondition`
> against that bound context — not merely validates vocabulary membership. The IR records passing
> checks in `precondition_result.checks`; a `prepared` binding also fills
> `context_binding.resolved` with metrics/dimensions/grains and lineage, while a raw-source binding
> answers the constitutive probes and an external one emits no resolved block. A precondition
> that is answerable-and-false, or that the loader **cannot answer** at all, is a
> loud compile-time fail — so an emitted IR only ever contains passing checks. See
> [`context_precondition`](#context_precondition-closed-predicate-vocabulary) and the
> [v0.3 binding](#v03--fine-grained-context-binding) section below.
>
> The coarse `context_binding.project` locator is **retained**: a back-end uses it to name the layer
> it queries, and each binding kind gives it its own meaning. Fine-grained binding is additive, not a
> replacement.

---

> **Umbrella model:** how the IR's declared capabilities are matched against a target runtime at
> dispatch (native / realize-via / degrade / fail) is defined in `capability-model`. The v0.3
> section below is a specific capability resolved under that model.

## IR version compatibility

`warble_ir_version` is a closed, exact-match contract, not a semver range: every back-end accepts
**only** the version(s) listed below and loud-fails naming both the rejected and the supported
version on anything else — there is no best-effort or partial parse of an unrecognized version.

| Consumer | Accepted `warble_ir_version` | Where the accepted version is declared |
| --- | --- | --- |
| `core` (`warble compile`) | emits `0.9` | the `"warble_ir_version"` literal in `core/src/compile.rs` |
| `dispatcher/claude-code-cli` | `0.9` | `SUPPORTED_IR_VERSION` in `dispatcher/claude-code-cli/src/ir.rs` |
| `dispatcher/vercel` | `0.9` | `SUPPORTED_IR_VERSION` in `dispatcher/vercel/src/emit.rs` |
| `dispatcher/claude-agent-sdk` | `0.9` | `SUPPORTED_IR_VERSIONS` in `dispatcher/claude-agent-sdk/src/ir.ts` |
| `dispatcher/codex-local` | `0.9` | `SUPPORTED_IR_VERSION` in `dispatcher/codex-local/src/ir.ts` |

Each back-end copies this value rather than importing it from `core` or from another back-end: a
back-end shouldn't need a Rust dependency edge just to know a version string, and independent copies
are what make the core-owned lockstep test below a meaningful check rather than a formality. (This is in the
same spirit as invariant 2 (zero-wren) in
[`CONTRIBUTING.md`](https://github.com/Canner/Warble/blob/main/CONTRIBUTING.md#invariants--preserve-these), though that invariant itself
only constrains what `core` and the components may depend on, not what depends on them.) Three of
the four back-ends (`vercel`, `claude-agent-sdk`, `codex-local`) also stamp the version onto emitted
artifacts as advisory `min`/`max` metadata — for example, the `vercel` bundle's own
`compat.min_ir_version` / `compat.max_ir_version`. The Codex manifest derives that advisory pair
directly from its enforcement constant instead of copying the value again. Artifact compatibility
is informational, not itself an input enforcement check.

`@warble/claude-agent-sdk` and `@warble/codex-local` additionally each declare a `peerDependencies`
entry on [`@warble/ir-spec`](https://github.com/Canner/Warble/blob/main/packages/ir-spec) — a dedicated npm package whose own version *is*
the IR version (see [IR version to npm version mapping](#ir-version-to-npm-version-mapping) below) —
plus an advisory `"warble": { "irVersion": "0.9" }` field in the same `package.json`. This makes the
IR version a dispatcher speaks visible in the npm dependency graph without opening the package.
**Neither dispatcher imports `@warble/ir-spec`** — the peer is a declaration, not a dependency edge,
and each dispatcher keeps enforcing its own copy of `SUPPORTED_IR_VERSION`(S) above. `@warble/ir-spec`
also bundles this document itself (as `ir-schema`, alongside `index.js`/`index.d.ts`) as a frozen
snapshot for the IR version it publishes — a published npm version is immutable, so a snapshot as of
that version is worth more than a live link back to this file on `main`, which points at whatever the
spec later became. `just publish-check` fails if `packages/ir-spec/ir-schema.md` and this document
ever diverge, since a publish is exactly the point that drift becomes irreversible. Keeping it in
sync is not a manual step: `npm run gen:reference` in `docs/site/` writes it from this document
alongside the generated reference pages, and the docs-site CI drift check covers it on the same
footing, so editing this document and regenerating is all there is to it. The snapshot has to be a
real committed file rather than a symlink — `npm pack` does not dereference one, it silently omits
the file and ships a package with no spec in it. Counting the
producer (what `core` actually emits) alongside every independent consumer/advisory copy, the
`@warble/ir-spec` package's own version, its `index.js` and `index.d.ts` version constants/literals,
both dispatchers' peer declarations, both dispatchers' advisory `warble.irVersion` fields, and the
spec title, there are **eighteen** locations that must agree:

| # | Location | Kind | Checked by |
| --- | --- | --- | --- |
| 1 | `core/src/compile.rs` — the `"warble_ir_version"` literal it emits | Producer | `core/tests/ir_version_lockstep_tests.rs` |
| 2 | `dispatcher/claude-code-cli/src/ir.rs` `SUPPORTED_IR_VERSION` | Enforcement | `core/tests/ir_version_lockstep_tests.rs` |
| 3 | `dispatcher/vercel/src/emit.rs` `SUPPORTED_IR_VERSION` | Enforcement | `core/tests/ir_version_lockstep_tests.rs` |
| 4 | `dispatcher/claude-agent-sdk/src/ir.ts` `SUPPORTED_IR_VERSIONS` | Enforcement | `core/tests/ir_version_lockstep_tests.rs` |
| 5 | `dispatcher/codex-local/src/ir.ts` `SUPPORTED_IR_VERSION` | Enforcement + manifest advisory source | `core/tests/ir_version_lockstep_tests.rs` |
| 6 | `dispatcher/vercel/src/emit.rs` `MIN_SUPPORTED_IR_VERSION` | Advisory | `core/tests/ir_version_lockstep_tests.rs` |
| 7 | `dispatcher/vercel/src/emit.rs` `MAX_SUPPORTED_IR_VERSION` | Advisory | `core/tests/ir_version_lockstep_tests.rs` |
| 8 | `dispatcher/claude-agent-sdk/src/manifest.ts` `MIN_SUPPORTED_IR_VERSION` | Advisory | `core/tests/ir_version_lockstep_tests.rs` |
| 9 | `dispatcher/claude-agent-sdk/src/manifest.ts` `MAX_SUPPORTED_IR_VERSION` | Advisory | `core/tests/ir_version_lockstep_tests.rs` |
| 10 | This document's title (`warble_ir_version: 0.9`) | Spec | `core/tests/ir_version_lockstep_tests.rs` |
| 11 | `packages/ir-spec/package.json` `"version"` (mapped `x.y` -> `x.y.0`) | Producer (npm) | `core/tests/ir_version_lockstep_tests.rs` |
| 12 | `packages/ir-spec/index.js` `IR_VERSION` | Advisory | `core/tests/ir_version_lockstep_tests.rs` |
| 13 | `dispatcher/claude-agent-sdk/package.json` `peerDependencies["@warble/ir-spec"]` (mapped `x.y` -> `x.y.x`) | Declaration | `core/tests/ir_version_lockstep_tests.rs` |
| 14 | `dispatcher/claude-agent-sdk/package.json` `warble.irVersion` | Advisory | `core/tests/ir_version_lockstep_tests.rs` |
| 15 | `dispatcher/codex-local/package.json` `peerDependencies["@warble/ir-spec"]` (mapped `x.y` -> `x.y.x`) | Declaration | `core/tests/ir_version_lockstep_tests.rs` |
| 16 | `dispatcher/codex-local/package.json` `warble.irVersion` | Advisory | `core/tests/ir_version_lockstep_tests.rs` |
| 17 | `packages/ir-spec/index.d.ts` `export declare const IR_VERSION` type literal | Advisory (type) | `core/tests/ir_version_lockstep_tests.rs` |
| 18 | `packages/ir-spec/index.d.ts` default-export `IR_VERSION` type literal | Advisory (type) | `core/tests/ir_version_lockstep_tests.rs` |

This table's scope is contract-bearing declarations — constants and literals something actually
compares against — not every place `warble_ir_version` appears in prose. Each back-end's `ir` module
doc comment also mentions the current version for a human skimming the file (e.g. `//! Typed view of
the Warble IR (warble_ir_version: 0.7)`); nothing checks those comments, and a version bump can leave
them stale without breaking anything. They are deliberately not extra rows — update them as a
courtesy to the reader, not because a test requires it.

`core/tests/ir_version_lockstep_tests.rs` is the sole cross-target lockstep owner: it text-parses
every contract-bearing declaration above and asserts that each equals the version core emits (rows
11, 13, and 15 first pass the emitted version through the mapping below, since they are npm
identifiers, not copies of the raw `x.y` string; the table marks which ones). The target-local `ir_version_tests.rs` files only exercise their own
unsupported-version rejection and no-partial-output behavior; they do not scrape other targets'
sources. (`core/src/lib.rs`'s doctest and `core/tests/compile_tests.rs` also assert row 1's literal
directly, but aren't listed as separate lockstep-tested locations — they self-guard, failing the
moment `compile.rs` changes without a matching update there.) When `warble_ir_version` changes,
update all eighteen rows in the same change.

### IR version to npm version mapping

`@warble/ir-spec` is **not** version-locked to the Cargo workspace version (`0.4.0` and friends,
tracked separately — see [`RELEASING.md`](https://github.com/Canner/Warble/blob/main/RELEASING.md#ir-version-vs-crate-version)); it moves
only when `warble_ir_version` moves, on its own release line. The mapping from IR version to npm
version is fixed and mechanical:

- IR version `x.y` maps to npm version `x.y.0` — the patch component is **always** zero.
- A dispatcher's `peerDependencies["@warble/ir-spec"]` range is `x.y.x` — e.g. IR `0.7` is npm
  version `0.7.0` and peer range `0.7.x`.
- An IR version with anything other than exactly two dot-separated numeric components (a three-part
  `x.y.z`, or a non-numeric component) has **no defined mapping** and is rejected by
  `core/tests/ir_version_lockstep_tests.rs` at the point it tries to compute rows 11, 13, and 15 — it
  panics rather than guessing a truncated or extended version.

This mapping is what a future releaser bumping `warble_ir_version` needs to reproduce by hand when
publishing the next `@warble/ir-spec` version (row 11) and updating both dispatchers' peer ranges
(rows 13 and 15) — see the bump procedure in [`RELEASING.md`](https://github.com/Canner/Warble/blob/main/RELEASING.md).

### When `warble_ir_version` must change

Any change to the IR shape requires a version bump — **including a purely additive one** (a new
optional field, a new enum arm nothing yet emits, a key that quietly defaults when absent). This is
not a formality; it is the precondition for the exact-match policy above to mean anything.

An additive field shipped without a version bump is invisible to enforcement. A back-end built
against the previous shape keeps declaring the same `warble_ir_version`, so the version check passes
and the back-end never even notices a new field exists; an unrecognized key is dropped during
deserialization and the consumer behaves exactly as it did before. Nothing fails, loud or otherwise,
and there is no signal anywhere that the wire contract moved. The version bump *is* the mechanism
that turns "the IR grew" into an observable event. Skip it, and additive growth becomes undetectable
growth — the exact-match check has nothing left to compare against, because both sides still agree on
a version number that no longer describes the same contract.

Bumping unconditionally also keeps a retreat path open. Widening the accepted-version policy later —
for example, moving from a single exact version to an accepted range — is a non-breaking relaxation
of what is enforced today. Starting from a wide range and later narrowing it is a breaking change for
whoever came to depend on the wider behavior in the meantime. Exact-match is the strictest available
starting point, so keeping it strict now is what preserves the option to loosen it later without
having already given up the ability to say no.

None of this is free: a bump touches all eighteen places above — held together by the core-owned Rust
lockstep test — *and* it invalidates any artifact a consumer has already stored from a previous IR version — a
committed bundle or compiled snapshot built against the old version now names a version no current
back-end accepts, and must be regenerated rather than merely re-read.

## Top-level shape

```jsonc
{
  "warble_ir_version": "0.9",
  "profile": "orders-analytics",          // profile.yml `profile:`
  "context_binding": {                    // resolved from profile `context:` + context/binding.yml
    "project": "examples/jaffle-wren",    // coarse path to a wren project (retained for back-ends)
    "binding_mode": "runtime_selected",
    "resolved": {                         // v0.3 fine-grained binding — what the ContextLoader learned
      "metrics": [                        // declared cube measures + implicit numeric columns
        { "name": "total_revenue", "declared": true, "additivity": "additive" },
        { "name": "avg_order_value", "declared": true, "additivity": "non_additive" },
        { "name": "amount", "declared": false }        // implicit column: additivity not expressible
      ],
      "dimensions": [ { "name": "status", "temporal": false }, { "name": "order_date", "temporal": true } ],
      "time_dimensions": ["order_date"],
      "models": ["customers", "orders", /* … */],
      "lineage": { "nodes": 15, "edges": 12, "resolvable": true }   // summary only; the full DAG stays in the bound document
      // when the project carries consumer artifacts, `lineage` additionally reports
      //   "consumers": { "queries": 2, "dashboards": 1 }            // query:/dashboard: node counts
      // and, when construction had to degrade (e.g. a consumer's SQL didn't parse),
      //   "diagnostics": ["query:broken: statement did not parse as SQL; …"]   // no silent caps
      // — both keys are ABSENT (not empty) on a project without consumers/degradations,
      // so pre-consumer IRs are byte-identical.
    }
  },
  "config": {},                           // reserved profile-level config block; optionally carries `capability_ceiling`
  "slots": [                              // additive; present only when the PROFILE declares slots — see `slots` below
    { "name": "plan_mode", "default": "off", "present_when": "plan_mode_available",
      "variants": { "on": "…rendered…", "off": "…rendered…" } }
  ],
  "components": [ /* one resolved component node, see below */ ]
}
```

### `config` — one optional field in 0.7

`config` carried one field, `tier_policy`, from the first IR through `0.5`. `0.6` removed it, and
the block was emitted as `{}` until the addition documented below gave it its first surviving
field.

`tier_policy` was a profile-wide tier stance (`cost_sensitive`) that the compiler was meant to
resolve into per-step tiers. Only the field ever landed. No back-end read it, its value was never
validated against any vocabulary, and compiling the same profile with `cost_sensitive`, `null`, or
an invented string produced byte-identical dispatch output — so a profile declaring it advertised
cost control it did not have.

It was removed rather than implemented because the rule it needs does not exist and the obvious
rule is measurably wrong: eval puts a blanket downgrade of `answer_query` at no accuracy cost and
~3× cheaper on a clean schema, and at 0.93 → 0.60 execution accuracy on a messy one. Which steps
are safe to downgrade is a property of the **bound context**, not of the profile, so a static
profile-level string cannot express it. Per-step `tier_overrides` on a mount remains the honest
control (see [`profile-schema.md`](/reference/profile-schema#61-tiers-not-model-names)).

The block itself stays so that profile-level config which *can* be honored is an additive change
rather than the reintroduction of a removed key.

#### `capability_ceiling` (additive since v0.7)

When a profile declares `capability_ceiling` — a list of capability strings — the compiler carries
it into `config` verbatim:

```jsonc
"config": {
  "capability_ceiling": ["sql_execution", "chart_rendering"]
}
```

A profile that omits `capability_ceiling` compiles exactly as before this field existed: `config`
stays `{}`.

The ceiling is a compile-time *authorization* check ("may a component of this profile require
this capability at all"), not the dispatch-time capability *resolution* every component's
`required_capabilities` already goes through against a target's profile (native / realize-via /
degrade / fail — see the compile-time checks table below). The two gates are independent: a
capability can pass the ceiling and still fail resolution against a given target, and the ceiling
is evaluated once at compile time regardless of which target the IR is later dispatched against.
A component whose `required_capabilities` names anything outside the profile's declared ceiling
fails compile before resolution is ever attempted.

Containment is exact string-set matching — no hierarchy or prefix inference on the `:` qualifier
some capability names use. A ceiling of `sql_execution` does **not** admit a component requiring
`sql_execution:read_only`; the qualifier is not an ordering, and a profile that means to allow the
narrower capability must list it explicitly alongside (or instead of) the broader one.

## Component node (resolved: component fields ⊕ supported profile mount fields)

```jsonc
{
  "id": "generate_dashboard",
  "entrypoint": true,                    // resolved mount eligibility; defaults true in authoring
  "verb": "generate_dashboard",
  "type": "analytical",                   // analytical | assertive | mutating | constitutive | orchestrating
  "realization_kind": "skill",            // required in component.yml; a profile mount may replace it
  "context_binding": {                    // per-node; POC = same coarse project as top-level
    "project": "examples/jaffle-wren",
    "binding_mode": "runtime_selected"
  },
  "context_requirements": [               // human-readable shape strings — always emitted, may be []
    "a wren project (semantic layer) to build dashboards over"
  ],
  "context_precondition": [],              // dashboard delegates panel data-shape checks to answer_query
  "params": [                             // always emitted, may be []
    { "name": "topic_default", "bind": "optional", "default": "overview" }   // profile-bound (bind)
  ],
  "binds": {                              // additive; present only when >=1 bind-family param has a value
    "topic_default": "overview"           // mount didn't supply one, so this is the declared default
  },
  "precondition_result": {                // per-predicate evaluation outcome (v0.3, see §checks)
    "status": "pass",                     // always "pass" in emitted IR — a failing predicate loud-fails
    "checks": []                          // one entry per declared context_precondition, in order
  },
  "brief": "…shared framing for every step, placeholders substituted…",  // additive; present only when authored — see below
  "slots": [                              // additive; present only when the component declares slots — see below
    { "name": "verification", "default": "base",
      "variants": { "base": "…rendered…", "terse": "…rendered…" } }
  ],
  "assets": [                             // additive; present only when the component declares assets — see below
    { "path": "themes/dark.css", "hash": "sha256:9869fecc…", "bytes": 22 }
  ],
  "prompt_fragment": "…rendered skill instructions…",  // see §prompt rendering
  "llm_calls": [                          // per-step tier, order preserved from component llm_steps
    { "name": "plan_dashboard", "tier": "strong", "conditional": false, "when": null,
      "consumes": [], "produces": "dashboard_plan",
      "prompt": "<plan_dashboard.md rendered, placeholders substituted, no ## header>" },
    { "name": "compose_layout", "tier": "cheap", "conditional": false, "when": null,
      "consumes": ["dashboard_plan"], "produces": "dashboard",
      "component_calls": [{ "alias": "answer", "component": "answer_query" }],
      "prompt": "<compose_layout.md rendered>" }
    // a conditional step instead carries e.g. "conditional": true, "when": { "guard": "on_failure", "target": "generate_sql" }
    // — see `llm_calls[].when` below
    // a step may also narrow its tool boundary and/or mark its artifact exclusive, e.g.
    // "capabilities": ["sql_execution:read_only"], "produces_exclusive": true — both additive,
    // omitted here because neither step below declares them; see `llm_calls[].capabilities` /
    // `llm_calls[].produces_exclusive` below
  ],
  "guardrails": [                         // resolved; `locked` is the normalized lock-state
    { "name": "read_only_execution", "locked": true },
    { "name": "artifact_write", "locked": true, "scope": "." }
  ],
  "trigger": { "kind": "one_shot" },      // one_shot | scheduled | event
  "required_capabilities": [              // declarations, derived llm:<tier>, component_invocation
    "render_contract", "artifact_write", "llm:per_step_tier", "llm:strong", "llm:cheap",
    "component_invocation"
  ],
  "borrowed_actions": [],
  "eval_ref": "generate_dashboard.eval",  // legacy reference string; retained for back-compat
  "eval": {                               // structured form; present only when authored
    "template_ref": "eval/",
    "metrics": ["answer_relevance", "chart_appropriateness"]
  },
  "effect": {
    "render_blocks": [
      { "type": "kpi_card", "fields": { "label": "string", "value": "number|string", "unit": "string?", "delta": "number?" } },
      { "type": "table", "fields": { "columns": "string[]", "rows": "row[]" } },
      { "type": "chart", "fields": { "chart_type": "bar|line|pie|area|scatter", "x": "string", "series": "string[]", "rows": "row[]" } },
      { "type": "definition", "fields": { "sql": "string", "source_tables": "string[]", "filters": "string[]?" } }
    ],
    "outcome": {
      "kind": "none"                      // none | assertion | mutation | dispatch — stays this 4-value union
      // optional facets below are parsed today but not yet consumed by the MVP (analytical) back-ends
      // — forward-declared, not silently dropped. See §effect.outcome facets.
      // "verdict_type", "emits"                    (assertive)
      // "target", "change_type"                    (mutating)
      // "routable_scope"                            (orchestrating)
    }
  }
}
```

### New/expanded fields, one by one

#### `context_requirements`

An array of human-readable shape strings — what "shape" of context this component needs, in
prose (not a binding). **Always emitted, may be `[]`** (as it is on the `dashboard` component in
`examples/render-demo/ir.golden.json`, which declares no requirements). Not machine-checked today; it exists
for discoverability (Hub listings, docs) alongside the machine-checked `context_precondition`.

#### `context_precondition` (closed predicate vocabulary)

An array of structured predicates, each `{ "predicate": <name>, "args"?: {…} }`. **Always emitted,
may be `[]`.** `predicate` must be one of exactly eleven names:

| Predicate |
| --- |
| `mdl_parseable` |
| `has_metric` |
| `has_queryable_dimension` |
| `has_time_dimension` |
| `has_groupable_dimension` |
| `metric_additive` |
| `model_has_timestamp` |
| `lineage_resolvable` |
| `wren_project_exists` |
| `source_introspectable` |
| `raw_docs_readable` |

`args` is optional per entry (predicate-specific, e.g. a metric/dimension name to check). An arg
value may be the literal to check, or a **bind reference** `"$param:<name>"` naming one of the
component's own `params[]` entries — compile substitutes it with that param's *effective* value
(the profile mount's supplied bind, or else the param's declared `default`; see
[`params`](#params) and [Resolution rules](#resolution-rules)) before evaluating the predicate.
`$param:<name>` naming a param the component doesn't declare is a loud compile-time fail (an
authoring bug, caught immediately rather than surfacing later as a confusing "unanswerable").
A declared param with no effective value (an unsupplied `bind: optional` param with no `default`)
makes the referencing precondition **unanswerable** — the same refuse-rather-than-guess outcome as
an unanswerable predicate, not a silent skip. The IR always carries the **resolved** value in
`context_precondition[].args`, never the unresolved `"$param:<name>"` template — a back-end reading
the IR never needs to know binding happened. Compile validates vocabulary membership (an unknown
predicate name is a loud fail) **and evaluates each predicate against the bound context** through
the injected `ContextLoader`. Evaluation has three outcomes:

- **pass** — the predicate holds; recorded in `precondition_result.checks`.
- **fail (answerable-and-false)** — the predicate is answerable but does not hold → loud compile
  fail (`… not satisfied by the bound semantic layer`).
- **unanswerable** — the active adapter cannot express the answer → a *different* loud fail
  (`… cannot be evaluated …`), never a silent false. `metric_additive` is unanswerable without a
  declared metric; a pinned `model_has_timestamp` is unanswerable when its model is undeclared; and
  the two raw-shape predicates are unanswerable on adapters that cannot probe raw input.

`metric_additive` is the one semantic predicate. **Existential by default** (no `args`): it passes
iff the layer declares at least one additive metric, fails if declared metrics exist but none are
additive, and is unanswerable if no declared metric exists at all. **Pinned** (`args: { metric:
<name> }`): the named metric must be a declared measure — additive → pass, non-additive → fail, not
declared → unanswerable. The per-metric decision a general component needs at *run* time (which
metric did the user pick?) stays a runtime guard; compile time proves a valid target exists and that
additivity is decidable in this Context.

`model_has_timestamp` follows the same existential/pinned shape. **Existential by default** (no
`args`): passes iff *any* declared model has a timestamp column, never unanswerable (a project with
zero models still has a well-defined — false — answer). **Pinned** (`args: { model: <name> }`,
typically via `$param:` against a `bind`-family param naming a model): the named model must be
declared — has a timestamp → pass, no timestamp → fail, not a declared model at all →
unanswerable. This is what makes `binding_mode: pinned` meaningful for a component like
`monitor_freshness`: binding the component to a specific, timestampless model is caught at compile
time instead of failing confusingly at run time.

`source_introspectable` and `raw_docs_readable` are the constitutive raw-shape predicates. A
`RawSourceContext` obtains their values from raw-source files; `PreparedContext` uses the optional
flags supplied by the host. For either predicate, `Some(true)` passes and `Some(false)` is an
answerable failure. A missing prepared flag or an external context returns `None` (unanswerable),
which is a loud compile failure rather than a guessed false.

#### `params`

An array, **always emitted, may be `[]`.** Each entry is exactly one of two shapes:

- **Profile-bound**: `{ "name", "bind": "required" | "optional", "default"? }` — supplied (or
  defaulted) by the profile at compile time; see [Resolution rules](#resolution-rules).
- **Runtime-injected**: `{ "name", "source": "runtime-injected" }` — supplied by the runtime at
  dispatch/run time, never committed to git (e.g. a database `connection`, or `model_binding`,
  the tier→concrete-model binding).

An entry must declare **exactly one** of `bind` or `source` — declaring both, or neither, is a loud
compile-time fail. The only accepted `source` value today is `"runtime-injected"`; any other value
is also a loud compile-time fail.

#### `binds`

An object, **additive: present only when the component has at least one `bind`-family param with
an effective value; omitted entirely otherwise** (no empty `{}`). Keys are param names; values are
each param's *effective* value — the profile mount's supplied bind, or else the param's declared
`default` when the mount didn't supply one. `source: runtime-injected` params are never included
(their value doesn't exist until dispatch/run time). This is the one place in the IR a back-end (or
a human reading `ir.json`) can see, without cross-referencing `profile.yml`, exactly what a
component was bound to at compile time — the same map compile itself uses to resolve `$param:`
references in `context_precondition[].args` (see above), so the two are always consistent with each
other by construction.

```jsonc
"params": [
  { "name": "model", "bind": "required" },
  { "name": "expected_cadence", "bind": "optional", "default": "24h" }
],
"binds": { "model": "orders", "expected_cadence": "24h" }
// "model" came from the profile mount's `bind:`; "expected_cadence" fell back to its default
// because the mount didn't supply one.
```

#### `llm_calls[].conditional`

A boolean, **always emitted, defaults to `false`.** It marks a step that only runs sometimes; *why*
it's conditional is carried separately in `when` (below), not in this flag. The composition layer
stays declarative: `conditional`/`when` name a closed-vocabulary guard, never a condition
expression — the actual mechanics of what to do (retry, skip, escalate) live inside the step's own
hook/prompt, never in the profile/composition layer. This keeps invariant #3 (the composition layer
never grows a data-flow DSL) intact.

#### `llm_calls[].when` (closed guard vocabulary, additive since v0.3)

`{ "guard": <name>, "target": <string> }`, or `null` — **always emitted as a key** (present with a
`null` value when the step isn't conditional, mirroring `produces`'s always-present-key style; never
omitted). `guard` must be one of exactly three names:

| `guard` | `target` | Meaning |
| --- | --- | --- |
| `on_failure` | an upstream step name | Runs only if that step failed |
| `on_flag` | a dotted `artifact.field` | Runs only if that boolean field on a produced artifact is true |
| `on_missing` | an artifact name | Runs only if that artifact was not produced |

Compile enforces the full `(conditional, when)` matrix as a loud fail:

- `conditional: true` with no `when` — refused; bare `conditional: true` no longer implies a
  condition.
- `when` present with `conditional` omitted — the step is conditional (`when` implies it); the IR
  carries `conditional: true`.
- `when` present with `conditional: false` — refused; the two contradict each other.
- an unknown `guard` name, an empty `target`, or an `on_flag` target with no `.` — all refused.

This shape was introduced as part of the `0.3` IR contract. Whether — and how — a back-end realizes
`when` is a per-back-end decision, not a schema requirement; any future shape change still requires
an IR version bump under the policy above. As of this writing:

- `dispatcher/vercel` realizes it as one of two well-defined shapes: an `on_failure` guard
  targeting the immediately-preceding call folds into that call's own bounded repair loop; every
  other guard in the closed vocabulary is an independent step whose guard the bundle *consumer*
  evaluates deterministically at runtime (see `dispatcher/vercel/src/classify.rs`). A `when`/
  `conditional` shape outside the closed vocabulary — an unrecognized guard name, or `conditional`
  and `when` disagreeing about whether a guard exists — fails loudly at emit time rather than
  being silently folded into either shape.
- `dispatcher/claude-agent-sdk` realizes it at runtime via a hybrid-staged executor (see
  `dispatcher/claude-agent-sdk/src/run.ts` / `conditional.ts`).
- `dispatcher/claude-code-cli` does not yet realize it — this back-end has no deterministic
  runtime to evaluate a guard against, so it still treats `conditional` as an opaque flag and
  tolerates `when` without acting on it (see `dispatcher/claude-code-cli/src/ir.rs`).

A back-end that ignores `when` must do so as a documented, deliberate choice (as `claude-code-cli`
does above) — never as a silent fallback for a guard shape it was simply never taught to recognize.

#### `llm_calls[].capabilities` (additive)

`string[]`, an exact-string subset of the component's own `required_capabilities` — **omitted
entirely (not present as a key, not `null`) unless the step declares it**. A step that narrows its
capabilities compiles to `"capabilities": [...]` on that call's IR entry; a step that doesn't
compiles to exactly the IR it produced before this field existed. Compile validates the subset
relationship (exact string containment, no hierarchy) against the component's declared
`required_capabilities` and loud-fails, naming both the step and the offending capability, when a
step names one outside that set. This is a compile-time declaration of what a step is allowed to
need, not a runtime identity or actor concept: how a back-end scopes a step's own call is already a
per-back-end mechanism this field says nothing about.

```jsonc
{ "name": "plan_query", "tier": "strong", "conditional": false, "when": null,
  "consumes": [], "produces": "query_plan",
  "capabilities": ["render_contract"],
  "prompt": "…" }
```

#### `llm_calls[].produces_exclusive` (additive)

`bool` — **omitted entirely unless `true`.** A step's plain `produces` name is unchanged; this is a
separate provenance marker on that same artifact, meaning only the producing step is expected to
write it. Kept as an additive boolean rather than reshaping `produces` into an object. Like
`capabilities` above, it says nothing about *who* enforces exclusivity — that is whatever already
scopes a step's own call at the back-end.

```jsonc
{ "name": "run_query", "tier": "cheap", "conditional": false, "when": null,
  "consumes": ["query_plan"], "produces": "query_result",
  "produces_exclusive": true,
  "prompt": "…" }
```

#### `entrypoint` and `llm_calls[].component_calls` (since v0.8)

The composition contract adds two protocol fields:

```jsonc
{
  "id": "answer_query",
  "entrypoint": false,
  "llm_calls": [
    {
      "name": "compose_dashboard",
      "component_calls": [
        { "alias": "answer", "component": "answer_query" }
      ]
    }
  ]
}
```

`entrypoint` is a required resolved mount property, defaulting to `true` at the authoring boundary
for profiles written before it existed. `component_calls` is omitted when empty and otherwise is a
step-local static allowlist; its aliases resolve to unique mounted component identities after
overlays. A non-empty list also adds the required runtime-provided `component_invocation`
capability to the component and the declaring step's effective requirements.

The compiler rejects duplicate mounted identities, invalid or duplicate aliases, missing targets,
self-calls, and cycles before emitting the IR. See
[`component-composition`](/reference/component-composition) for the authoritative validation,
preparation, runtime, envelope, and compatibility rules.

#### `guardrails[].scope` / `threshold` and the `locked`/`overridable` normalization

`scope` and `threshold` are passthrough fields — each is present in the resolved IR **only when
authored** on the component. Their meaning is selected by `name` and the target: for example,
`artifact_write.scope` and `context_write_authz.scope` define distinct path boundaries, while a
threshold is guardrail-specific structured policy. The compiler preserves these values but does
not itself validate path containment or assign a universal meaning to every scope; a target that
claims support must consume the relevant field at its enforcement seam. Dropping a scope from a
scoped write guardrail widens the represented write boundary and is not a semantics-preserving
fallback. Both fields are omitted when not authored.

Authoring may declare `locked` and/or `overridable` on a guardrail, but the **IR only ever emits
`locked`** as its normalized lock-state. It is the single source of truth for whether a guardrail
is locked, while downstream consumers may also inspect the guardrail's `name`, `scope`, and
`threshold` to select and configure enforcement. At compile:

- authoring may declare **one** of `locked` or `overridable` (`overridable: true` normalizes
  to `locked: false`);
- declaring **neither** — a bare-name entry such as `- read_only_execution`, or a mapping with no
  lock key — normalizes to `locked: true`;
- declaring **both**, if they agree (`locked: true` + `overridable: false`, or `locked: false` +
  `overridable: true`), is accepted and normalized the same way;
- declaring **both** with a contradiction is a loud compile-time fail.

#### `eval` and `eval_ref`

`eval_ref` is the legacy synthesized reference string (`"<id>.eval"`) — kept for back-compat with
tooling that only needs a pointer. `eval` is the newer **structured form**, `{ "template_ref",
"metrics": [...] }`, present **only when authored** on the component (see `dashboard` in
`examples/render-demo/ir.golden.json`, which has no `eval` block and only `eval_ref`, vs. `generate_dashboard`
in `examples/demo-agent/ir.golden.json`, which has both). `eval` is what can actually drive an eval loop
(concrete metrics + template); `eval_ref` remains only a reference string.

#### `effect.outcome` facets

`outcome.kind` stays the stable 4-value union (`none | assertion | mutation | dispatch`) — the spine
does not grow a new arm. On top of `kind`, authoring may declare type-specific facets that are
**parsed and passed through the IR today but not yet consumed by the MVP (analytical) back-ends**:
they are forward-declared, not silently dropped.

| Facet | For `type` | Meaning |
| --- | --- | --- |
| `verdict_type` | `assertive` | the shape of the assertion's verdict |
| `emits` | `assertive` | events this outcome may publish (routing) |
| `target` | `mutating` | what's being mutated, e.g. `data` vs `context` |
| `change_type` | `mutating` | the kind of mutation |
| `routable_scope` | `orchestrating` | what this dispatch may route to |

#### `brief` (additive since v0.5)

Optional free-form text, authored on the component (or replaced wholesale by a profile mount, see
[`profile-schema.md`](/reference/profile-schema#3-profile--bind-a-harness-to-a-context)) and rendered with the
same `{{project}}` / `{{project_name}}` placeholder substitution as step prompts (§Prompt
rendering). Emitted **once, on the node itself** — never per-step — and present in the IR only when
authored; a component with no `brief` produces IR byte-identical to before this field existed.

The emitted value may be a **merge of two authored layers**: a profile's
[`system_prompt`](/reference/profile-schema#system_prompt--profile-level-framing-for-every-component) — shared
by every component that profile mounts — followed by a blank line and the component's own effective
brief. Either layer may be absent; with neither, the key is absent as described above. The merge
happens at compile time and deliberately adds no IR field, so a back-end that already reads `brief`
needs no change and the wire contract is unversioned by it. The trade-off is that the IR does not
record which half came from where.
Every back-end that assembles a system prompt places it in the same position: after the
machine-generated preamble, before the body, on both the driver and every subagent. See
[`profile-schema.md`](/reference/profile-schema#brief--authored-framing-shared-across-every-step) for the
authoring rule, the token-cost note, and the eval-invalidation note.

#### `description` / `examples` (additive, optional)

`description` is a string and `examples` a list of strings, both authored on the component and both
emitted onto the node only when authored and non-empty. They are part of the first released `0.5`
contract; a component with neither omits both fields. That omission preserves the compact serialized
shape, but does not relax the rule above: any future change to these fields' IR shape requires a
version bump.

Unlike `brief` they take **no placeholder substitution**: they describe the component to whoever is
choosing between components, and a description that only reads correctly once a project is bound
cannot serve a skill list published to another agent.

Both are validated at compile time rather than shipped broken: a `{{...}}` placeholder in either
field, or `examples` with no `description` (which every consumer reaches *through* the description),
is a loud failure.

Consumers are selectors, never the running agent's behavior: a back-end applies `description` to the
agent that *is* the component (including a per-step-split driver, whose internal subdivision is not
what the component is for) and leaves everything inside the component — per-step subagents and a
context-isolation child alike — its own internally-scoped line. Absent, a back-end synthesizes a line
from the node's shape instead. See
[`profile-schema.md`](/reference/profile-schema#description--examples--what-the-component-is-for).

---

#### `slots` (additive since v0.7)

`object[]` — **omitted entirely (not present as a key, not `[]`) unless the component declares
`slots:`.** A component without any compiles to exactly the IR it did before this field existed.

Each entry carries a `name`, a required `default`, a `variants` object, and `present_when` only when
authored:

```jsonc
"slots": [
  {
    "name": "verification",
    "default": "base",                    // always present; names a key of "variants"
    "present_when": "verification_enabled", // omitted entirely unless authored
    "variants": {
      "base":  "…rendered text, placeholders substituted…",
      "terse": "…rendered text…"
    }
  }
]
```

**Every variant is carried; none is selected.** This is the deliberate division of labour: compile
*transports* the alternatives, dispatch *chooses* between them. The consequence is that the IR stays
a complete description of what the model could be told — a reader can enumerate every wording without
running anything — at the cost of a larger document. Selecting at compile would have been smaller and
would have made the IR silent about the paths not taken.

**Variant keys are opaque.** Warble does not interpret, validate, or order them; the mapping from a
bound model (or any other runtime fact) to a key belongs to the host's dispatch fragment. A
consumer that hard-codes key names is coupling itself to one project's convention, not to this
schema.

**A slot is referenced from prompt text as `{{ slot.<name> }}`.** Deliberately a different syntax
from the `{{project}}` / `{{project_name}}` value substitutions, so a slot reference and a mistyped
placeholder are distinguishable; it is also Jinja-native attribute access, so the renderer can be
replaced without touching authored files. Variant text goes through the same substitution as a step
body or a `brief`.

**Names are unique project-wide** — a profile-level slot may not reuse a component-level name — so a
consumer can resolve `{{ slot.<name> }}` against a single flat name space rather than having to know
which layer the surrounding text came from.

**The same shape appears at two levels.** A component's slots are on its component node and belong
to that component's own prompt text (its steps and `brief`); a profile's slots are the **top-level
`slots` array** and belong to the profile's `system_prompt`. They are not merged, and a profile's
slots are deliberately not copied onto each component node — the flat name space is what makes that
unnecessary. Compile refuses a name declared at both levels rather than letting one shadow the
other, so a consumer never has to implement a precedence rule.

**`present_when` is a condition on the slot's presence, unrelated to `llm_calls[].when`.** When it
does not hold, the slot is removed rather than filled with any variant: an instruction describing a
withheld capability is worse than no instruction. Evaluating it is the host's job; compile only
carries it.

**Who resolves a slot.** Compile never picks a variant — every one travels in the IR — so a consumer
must substitute before a prompt is sent. Two back-ends do: the Agent SDK back-end takes the host's
table through its dispatch input, and the `warble` CLI resolves the IR document once, before any
target-specific type deserializes it, from repeated `--slot NAME=VARIANT` flags (`--slot NAME=`
removes a slot whose condition does not hold). A back-end that cannot yet resolve refuses an IR
declaring slots rather than emitting the placeholder.

**A slot nobody answers takes its `default` — with one exception.** A slot carrying `present_when`
and no answer is a loud failure, not a default: `default` covers "no opinion on the wording", and it
cannot cover "no opinion on whether this exists at all". Defaulting there is precisely the failure
the field exists to prevent.

**A consumer that records an IR hash to identify a run now records something narrower than it
looks.** Before slots, compile finished every string, so an IR hash fixed the prompt as well. Now
two runs can share one and have sent different prompts, so anything that needs to identify what a
model was told has to fingerprint the assembled prompts instead — and each back-end has to produce
it, since only dispatch knows the answer.

The contract is: **a digest per named prompt surface, plus a total over all of them**, taken as late
as possible — over the text that actually reaches the runtime, not over the plan a host may then
rebuild. The question is excluded (it is the caller's text and varies per turn by design, so
including it would make every turn unique and answer nothing). Per-turn content supply is excluded
too, and deliberately: it is not an IR construct, and when it lands it needs its own decision about
whether it joins the digest.

The surfaces, per back-end:

| Back-end | Surfaces |
| --- | --- |
| Agent SDK, from a plan | the driver's `systemPrompt` and each named subagent's prompt — what the single and split paths send as built. On the single-tier collapse path a component's `prompt_fragment` is folded into `systemPrompt` and `llm_calls[].prompt` is not read, so a one-step component's text is covered through the driver surface. |
| Agent SDK, per turn at run time | the `systemPrompt` and subagent prompts of every turn the runtime sends, reported one fingerprint per turn, plus — for a step bound to a local OpenAI-compatible endpoint — the role/content messages it posts, keyed by position and role, since such a step builds no SDK options at all. This is the only truthful source for the staged and hybrid-tool paths: a staged step's options carry a runtime preamble ahead of the step prompt, and the hybrid-tool driver composes a prompt from the step list that appears in no plan field. A plan-derived digest **must not** claim those. |
| Claude Code CLI | not yet produced — filed as a follow-up |
| vercel | not yet produced — filed as a follow-up |
| codex-local | not yet produced — filed as a follow-up |

**Take it from a plan only when the host sends that plan's options as built.** Otherwise take it at
the point of send. A host that rebuilds its options — replacing the system prompt, say — and then
records a plan-derived digest has recorded a prompt nobody received, which is worse than recording
nothing: it reads as evidence.

A back-end that grows a new prompt-carrying surface and does not add it to its digest narrows the
fingerprint silently. That is the same shape as an unresolved slot placeholder, one layer out, which
is why the surfaces are listed here rather than left implicit in each implementation.

**Display paths differ, and the two manifests differ from each other.** The rule above protects a
model; a reader is not one, so a display renders an unanswered condition's default rather than
refusing — what it shows is what the default binding would say, never a promise about what will be
sent. Whether a display needs resolving at all depends on its schema: the `warble manifest` output
omits prompt text structurally and so needs none, while the Agent SDK back-end's own manifest
carries each step's prompt and therefore resolves like any other consumer of that text.

#### `assets` (additive since v0.7)

`object[]` — **omitted entirely (not present as a key, not `[]`) unless the component declares
`assets:`.** Each entry is exactly `{path, hash, bytes}`:

```jsonc
"assets": [
  { "path": "themes/dark.css", "hash": "sha256:9869fecc…", "bytes": 22 }
]
```

`path` is as authored, relative to the component directory. `hash` is `sha256:<hex>` over the
file's bytes and `bytes` its length; **both are computed at compile and neither is authorable** — a
`hash:` or `bytes:` written in `component.yml` is a parse error. An author-supplied fingerprint
could only rot, and silently replacing one would leave the author trusting a field that means
nothing.

**An IR's assets travel beside it.** Because content is not carried (below) and no consumer can
re-read a component directory — there is none at dispatch, and a Hub component was resolved over the
network at compile — `warble compile` writes each component's asset content into a sibling directory
of the IR it emits: for `<dir>/ir.json`, into `<dir>/ir.assets/<component-id>/<authored path>`.
Nothing is created for a project that declares no assets.

Dispatch lands them at the authored relative path inside the agent's working directory and verifies
every file against its `hash`. **A manifest path is re-validated on the way in, twice.** Absolute
paths and `..` segments are refused as text; then the resolved location is checked against the
canonicalized root, so a syntactically clean path that reaches outside through a symlinked directory
is refused too — on the write side and on the read side. Compile checks what an author wrote against
the component directory, but an IR is a document that can arrive from anywhere, and the working
directory it lands in may be a real project somebody else has written to. Without both checks a
manifest is an arbitrary file write. **Both failure modes are loud**: a manifest entry with no file in the
travelling directory, and one whose content no longer hashes to the recorded value, each stop the
dispatch, and nothing is landed at all rather than part of a component's set. Silence there is the
defect this closes — a component that declared its files and received none.

The consequence to know: **the artifact that travels is the IR plus that directory.** Copying an
`ir.json` on its own and dispatching it fails loudly rather than running without the files, which is
the right direction but is a new failure to recognise.

**Content is not carried.** This is the deliberate contrast with [`slots`](#slots-additive-since-v07)
above, and the two together define the line: a slot variant is prompt text, so its content is read
into the IR and composed into a prompt; an asset is a file that must be present on disk when the
component runs, so only its identity travels. Embedding binaries — or dozens of stylesheets — in
every IR is not worth the size, and `bytes` exists so a consumer can price landing them first.

**Landing is the target's business.** Copy, symlink, or pre-bake into an image: the IR says what is
required and how to recognise it, never how to provide it. A consumer that finds an asset missing
or hash-mismatched at dispatch time has a real failure to report, but that check is not compile's.

**The hash is content identity, not a version number.** It supports "is this the same file", never
"is this newer" — deliberately the same stance freshness takes elsewhere in this spec. Do not infer
ordering from it.

## Resolution rules (front-end `warble compile` must implement) {#resolution-rules}

1. **Parse** `profile.yml`, each mounted `components/<id>/component.yml`, and `context/binding.yml`.
   Each `component.yml` is checked against `deny_unknown_fields` (applies to `component.yml` only,
   not `profile.yml` / `context/binding.yml`): an authoring field the schema
   does not recognize is a loud compile-time fail (never silently ignored).
2. **Merge** `IR.node = component fields ⊕ supported profile mount fields`:
   - `profile.components[].config` is accepted by the parser but ignored by the compiler; it does
     not override defaults, cadence, thresholds, or any other behavior.
   - `profile.components[].tier_overrides.{step}` overrides that step's `tier` in `llm_calls`.
   - `realization_kind`: the profile mount's value when it sets one, else the component's authored
     value, else the one its `type` implies (`analytical`/`orchestrating` → `skill`, `assertive` →
     `tool`, `mutating`/`constitutive` → `gated-tool`); a `type` outside that table with neither is a
     compile error.
   - Omitted component fields take their authoring defaults (`type: analytical`,
     `binding_mode: runtime_selected`, `trigger.kind: one_shot`, empty `render_blocks`,
     `outcome.kind: none`, `conditional` implied by `when`) — see `authoring`, "Defaults and
     derived values". The IR carries the filled-in values, so it has no notion of "omitted".
   - `required_capabilities`: the declared entries in authored order, then the `llm:<tier>` of every
     distinct effective step tier (after `tier_overrides`) not already declared, in first-appearance
     step order, then `component_invocation` when a step declares a component call.
3. **Fill required binds**: every component `params[].bind: required` must be supplied by
   `profile.components[].bind`. Missing → **compile error** (loud fail). Then **resolve effective
   binds**: for every `bind`-family param (required or optional), its effective value is the
   mount-supplied bind, or else the param's declared `default`, or else absent (only possible for
   `bind: optional` with no `default`). This effective-binds map feeds both the IR's additive
   `binds` facet (§`binds`, emitted only when non-empty) and the next step.
4. **Resolve `$param:<name>` references and evaluate `context_precondition`**: every entry's
   `predicate` must be a member of the closed eleven-name vocabulary (unknown → loud fail). Before
   evaluation, any `args` value of the form `"$param:<name>"` is substituted with that param's
   effective value from step 3 — `<name>` not naming a declared param → **compile error** (loud
   fail); naming a declared param with no effective value → the precondition is **unanswerable**
   (below), not silently evaluated against a missing value. The IR's `context_precondition[].args`
   always carries the **resolved** value, never the `"$param:<name>"` template. The predicate is
   then **evaluated** against the bound context via the injected `ContextLoader`:
   answerable-and-false → loud fail; unanswerable (`can_answer=false`) → a distinct loud fail; pass
   → recorded in `precondition_result.checks`.
5. **Validate `params` shape**: each entry must declare exactly one of `bind`/`source`; `source`, if
   present, must be `"runtime-injected"`. Violations → **compile error** (loud fail).
6. **Normalize `guardrails[].locked`**: resolve authored `locked`/`overridable` down to a single
   `locked` boolean per the rule above (neither declared → locked); contradictory declarations →
   **compile error** (loud fail).
7. **context_binding**: absent profile context emits explicit `null` at root and each node.
   With a binding, `project` = resolved path from `context/binding.yml` `project:`
   (kept as-authored: relative paths stay relative to the project-dir). `binding_mode` from component.
   (v0.3) `resolved` = the fine-grained block the `ContextLoader` produces from MDL introspection
   (metrics/dimensions/grains + lineage summary). The coarse `project` path is retained alongside it.
8. **prompt rendering** (see below) → `prompt_fragment` and per-step `llm_calls[].prompt`.
9. **tier**: carry the step's tier **name** as a string in `llm_calls` (the standard core is
   `strong`/`cheap`, but the vocabulary is open — a component may use custom tier names); do **not**
   resolve it to a concrete model (that is the dispatcher's runtime-injected job — see the
   `ModelConfig` / `warble dispatch --models-config` binding in `authoring` §6.1.1).

## Compile-time checks — all loud-fail (non-zero exit + clear message)

| Check | Trigger | Error |
| --- | --- | --- |
| bind-required | a `params[].bind: required` not supplied by profile | `missing required bind '<name>' for component '<id>'` |
| locked-guardrail override | profile tries to remove/weaken a `guardrails[].locked: true` | `cannot override locked guardrail '<name>' on component '<id>'` |
| unparseable context | the bound project does not assemble/parse (coarse floor) | `context precondition failed: bound project '<path>' is not a parseable wren project …` |
| unknown precondition predicate | `context_precondition[].predicate` not in the closed 11-name vocabulary | `unknown context_precondition predicate '<name>' on component '<id>' …` |
| precondition not satisfied | a predicate is answerable but evaluates false against the bound context | `context precondition '<name>' not satisfied by the bound semantic layer for component '<id>'` |
| precondition unanswerable | the adapter cannot express the answer (e.g. `metric_additive` with no declared metric, a raw-shape predicate on an MDL-only adapter, or a `$param:` reference with no effective value) | `context precondition '<name>' … cannot be evaluated … Refusing rather than answering wrongly.` |
| `$param:` references an undeclared param | a `context_precondition[].args` value is `"$param:<name>"` and `<name>` is not one of the component's own `params[]` | `precondition arg '<key>' on component '<id>' references '$param:<name>', but '<name>' is not a declared param of this component` |
| param bind/source exclusion | a `params[]` entry declares both `bind` and `source`, or neither | `param '<name>' must declare exactly one of 'bind' or 'source' for component '<id>'` |
| unknown param source | `params[].source` present but not `"runtime-injected"` | `unknown param source '<value>' for param '<name>' on component '<id>'` |
| contradictory guardrail lock state | a `guardrails[]` entry declares both `locked` and `overridable` with conflicting values | `guardrail '<name>' on component '<id>' declares contradictory locked/overridable` |
| underivable `realization_kind` | a component omits `realization_kind`, its `type` is outside the derivation table, and its mount sets none | `component '<id>' declares type '<type>', which implies no realization_kind; declare 'realization_kind' explicitly` |
| unknown authoring field | `component.yml` (the `ComponentFile` and its nested structs) contains a field the schema does not recognize | `unknown field '<name>'` (serde `deny_unknown_fields`) — note: applies to `component.yml` only in this phase, not `profile.yml` / `context/binding.yml` |
| conditional step missing `when` | `llm_steps[].conditional: true` with no `when` | `conditional step '<name>' on component '<id>' has no 'when' guard — …` |
| `when` guard beside `conditional: false` | `llm_steps[].when` present and `conditional: false` | `step '<name>' on component '<id>' declares a 'when' guard but sets 'conditional: false' …` |
| unknown `when` guard name | `llm_steps[].when.guard` not in the closed 3-name vocabulary (`on_failure`/`on_flag`/`on_missing`) | `unknown guard '<name>' in step '<step>' of component '<id>' …` |
| `when` guard invalid target | `llm_steps[].when.target` is empty, or `guard: on_flag` with a non-dotted target | `guard '<name>' in step '<step>' of component '<id>' has an empty target` / `… expects a dotted 'artifact.field' target …` |
| duplicate step name | two `llm_steps[]` entries share the same `name` | `duplicate step name '<name>' on component '<id>' — step names must be unique within a component` |
| duplicate `produces` artifact | more than one `llm_steps[]` entry declares the same `produces` name | `duplicate 'produces' artifact '<name>' on component '<id>' — more than one step declares it, most recently '<step>'; each artifact must have exactly one producer` |
| step consumes its own `produces` | a step's `consumes[]` entry equals that same step's own `produces` | `step '<step>' on component '<id>' consumes '<name>', its own 'produces' artifact — a step cannot consume what it produces; 'consumes' must name an earlier step's output` |
| step consumes an artifact no earlier step produces | a step's `consumes[]` entry is not the `produces` of any strictly-earlier step in `llm_steps[]` (covers both "no step produces it" and "only a later step produces it") | `step '<step>' on component '<id>' consumes '<name>', which no earlier step produces — add a preceding step with 'produces: <name>', or remove it from 'consumes'` |
| `on_failure` guard targets a non-earlier step | `when.guard: on_failure` and `when.target` does not name a strictly-earlier step in `llm_steps[]` (the target namespace is step names, not artifacts) | `guard 'on_failure' in step '<step>' of component '<id>' targets step '<target>', which is not a strictly-earlier step of this component — 'on_failure' can only observe the outcome of a step that has already run` |
| `on_missing` guard targets an unproduced artifact | `when.guard: on_missing` and `when.target` is not the `produces` of any strictly-earlier step (the target namespace is artifact/`produces` names, not step names) | `guard 'on_missing' in step '<step>' of component '<id>' targets artifact '<target>', which no earlier step produces` |
| `on_flag` guard targets an unproduced artifact | `when.guard: on_flag` and the artifact segment (before the first `.`) of the dotted `when.target` is not the `produces` of any strictly-earlier step | `guard 'on_flag' in step '<step>' of component '<id>' targets '<target>', but artifact '<artifact>' is not produced by any earlier step` |
| capability outside ceiling | profile declares `config.capability_ceiling` and a mounted component's `required_capabilities` names a capability not in that set (exact-string containment, no hierarchy inference) | `component '<id>' requires capability '<capability>', which is outside the profile's capability_ceiling (<declared set>)` |
| slot referenced but not declared | prompt text contains `{{ slot.<name> }}` and the component declares no such slot (including the case where it declares none at all) | `component '<id>' references slot '<name>' in its prompt text, which it does not declare (declared: <names>)` / `… but declares no slots` |
| slot declared but not referenced | a `slots[]` entry no prompt text of that component references | `component '<id>' declares slot '<name>' but no prompt text references '{{ slot.<name> }}'` |
| slot name unusable in a reference | a `slots[]` entry's `name` does not match `[a-z_][a-z0-9_]*`, so no `{{ slot.<name> }}` could ever resolve to it | `<owner> declares slot '<name>', which is not a usable slot name — a name must match [a-z_][a-z0-9_]* …` |
| `produces_exclusive` with no artifact | `llm_steps[].produces_exclusive: true` on a step that declares no `produces` | `step '<step>' on component '<id>' declares 'produces_exclusive' but produces no artifact …` |
| slot with no variants | a `slots[]` entry whose `variants` map is empty | `<owner> declares slot '<name>' with no variants` |
| slot `default` outside its variants | `slots[].default` names a key absent from that slot's `variants` | `<owner> declares slot '<name>' with default '<key>', which is not one of its variants (<keys>)` |
| duplicate slot name | two `slots[]` entries on the same component share a `name` | `component '<id>' declares slot '<name>' more than once` |
| unrecognised `{{ … }}` in prompt text | a step body, `brief`, mount `brief`, `system_prompt` or slot variant contains a `{{ … }}` that is not `project`, `project_name`, or `slot.<name>` | `unrecognised template syntax in <surface>: '{{ … }}' is not a known placeholder … A single brace needs no escaping …` |
| template statement or comment delimiter | the same surfaces contain `{%` or `{#` | `unrecognised template syntax in <surface>: '{%' is a template statement or comment delimiter, which Warble does not support …` |
| profile/component slot name collision | a `profile.yml` `slots[]` entry shares a `name` with any mounted component's `slots[]` entry | `profile '<profile>' declares slot '<name>', which component '<id>' also declares — slot names are shared across the whole project, so rename one of them` |
| profile slot referenced but not declared | `system_prompt` contains `{{ slot.<name> }}` and the profile declares no such slot | `profile '<profile>' references slot '<name>' in its system_prompt, which it does not declare (declared: <names>)` |
| profile slot declared but not referenced | a profile `slots[]` entry its `system_prompt` never references | `profile '<profile>' declares slot '<name>' but its system_prompt does not reference '{{ slot.<name> }}'` |
| duplicate profile slot name | two profile `slots[]` entries share a `name` | `profile '<profile>' declares slot '<name>' more than once` |
| asset path escapes its directory / is missing | an `assets[].path` is absolute, contains `..`, or names no existing file (the shared file-reference rule) | `asset '<path>' must be a relative path inside its own directory …` / `… does not exist: <path>` |
| authored asset `hash` / `bytes` | `component.yml` supplies either field on an `assets[]` entry; both are compile-computed and not authorable | `unknown field 'hash'` / `unknown field 'bytes'` (serde `deny_unknown_fields`) |
| slot variant reference escapes its directory / is missing | a `slots[].variants` value is absolute, contains `..`, or names no existing file (the shared file-reference rule, as for `prompt_ref`) | `slot '<name>' variant '<key>' must be a relative path inside its own directory …` / `… does not exist: <path>` |

`required_capabilities` is **declared** — plus the `llm:<tier>` entries and `component_invocation`
that compile derives — and is not enforced by the compiler (enforcement is the dispatcher/runtime's
job) — except against a profile's `config.capability_ceiling`,
which the compiler does check at compile time (see [`capability_ceiling`](#capability_ceiling-additive-since-v07)
above). The ceiling check is an authorization gate on what a component may declare; it never
substitutes for, and is unaffected by, the dispatch-time resolution that still happens later.

## Prompt rendering

For `realization_kind: skill`, `prompt_fragment` is a single instruction block the dispatcher
drops into the agent's system prompt. The front-end builds it by rendering each
`llm_steps[].prompt` text or `prompt_ref` markdown file **in declared order**, joined under `##`-level headers
named by step, with placeholders substituted from coarse context:

- `{{project}}` → `context_binding.project`
- `{{project_name}}` → basename of the project path
- `{{ slot.<name> }}` → **not** substituted here; carried through for dispatch to fill from that
  slot's variants (see [`slots`](#slots-additive-since-v07))

Surrounding whitespace inside the braces is ignored. **Any other `{{ … }}`, and any `{%` or `{#`,
is a compile error** in every prompt-text surface — step bodies, a component or mount `brief`, the
profile `system_prompt`, and slot variants. Single braces are untouched, so a prompt teaching a
model to emit JSON needs no escaping. There is deliberately no escape sequence for a literal `{{`:
the substitution is plain string replacement, not a template engine, so there is nothing to escape
for — and refusing the unrecognised forms is what lets a real engine replace it later without
migrating any authored file.

Each `llm_calls[]` entry also carries its own **per-step rendered `prompt`** — the same
substitution as `prompt_fragment`, but rendered **per step and without** the `## <name>` header.
This exists because a step must be realizable in isolation on any runtime: isolation severs shared
context, so both the step's own instructions and its named `consumes`/`produces` I/O slots must be
explicit on the step itself. `consumes`/`produces` are named slots only — no conditionals/loops
(that composition-level restraint is what `llm_calls[].conditional`, above, exists to cover without
growing a data-flow DSL). Absent `consumes` → `[]`; absent `produces` → `null`.

**Two realizations of the same IR:**

- `prompt_fragment` (joined) is what an in-loop runtime uses — the driver runs every step against
  one model in one context.
- `llm_calls[].prompt` (per-step) is what a runtime that splits into isolated calls uses — each
  step's prompt plus its `consumes`/`produces` slots is enough to realize it as a standalone
  invocation.

One IR feeds both realizations; nothing here is runtime-specific. `required_capabilities` carries
`llm:per_step_tier` — the generic requirement "every LLM call must run at its declared tier" — and
never names a mechanism.

### Compile-time resolution against a target runtime (loud-fail, per the checks table above)

| Runtime supports… | Realization |
| --- | --- |
| per-step tier natively (in-loop model switch) | run steps in-loop; I/O contract unused |
| only `isolated_invocation` (tier-bound sub-call) | realize each divergent-tier step as an isolated call; marshal via `consumes`/`produces` |
| neither, and the component has heterogeneous tiers | **compile-time loud fail** |

### Runtime-general realization (same IR, borrowed mechanisms)

| Runtime | Satisfies `llm:per_step_tier` by | Needs I/O contract |
| --- | --- | --- |
| Claude Code CLI (static files) | one **subagent** per divergent-tier step (own `model:`); driver marshals | ✅ |
| Claude Agent SDK (programmatic) | `query({options})` picks the model per step — in-loop | ❌ |
| LangGraph | bind each node to its own LLM | ❌ (edges carry it) |
| Omnigent / meta-harness | a tier-bound sub-component it manages | ✅ |

The dispatcher stays enum-keyed and thin: it reads `llm:per_step_tier` + the I/O contract and
maps to whatever its runtime provides. Mechanism (spawn/collect/marshal) is **borrowed**, never a
Warble differentiator.

---

## Golden example

`warble compile ./examples/demo-agent -o ir.json` against the demo project in this repo must produce an
IR equal to `examples/demo-agent/ir.golden.json` (committed alongside, used as the core's fixture test).
`warble compile ./examples/render-demo -o ir.json` similarly must equal
`examples/render-demo/ir.golden.json`. Both goldens use the current v0.9 contract:
`context_requirements`, `context_precondition`, and `params` are always present (possibly `[]`, as
on `dashboard`), while `eval` appears only on `generate_dashboard` and `scope: "."` appears only on
render-demo's authored `artifact_write` guardrail.

---

## v0.3 — fine-grained context binding {#v03--fine-grained-context-binding}

Where v0.2 carried a coarse project path and *declared* preconditions, v0.3 made the front-end
**probe the bound context**. A host injects a `ContextLoader` (the trait lives in core, sans-IO).
Warble ships `PreparedContext` — which reads a projection the layer's own owner wrote, so any
semantic format binds without Warble speaking it — plus `RawSourceContext` for raw constitutive
input and `ExternalContext` for a layer held elsewhere; a host may supply its own loader.

## What lands in the IR
- For a prepared binding, `context_binding.resolved` summarizes the projection supplied by the host: `metrics`
  (`{name, declared, additivity?}` — a declared measure carries host-supplied additivity; an
  implicit numeric column does not), `dimensions` (`{name, temporal}`), `time_dimensions`, `models`,
  and a `lineage` summary (`{nodes, edges, resolvable}`, plus optional `consumers` counts and
  `diagnostics` — see `blast-radius` §3; both keys are omitted when empty). The full lineage DAG
  stays in the context loader; the IR carries only the summary. Warble does not inspect the semantic
  format or refresh the host's snapshot. A raw-source loader emits an empty
  semantic inventory while answering its raw-shape probes; an external adapter omits `resolved`.
- `precondition_result.checks` — one `{predicate, outcome}` per declared precondition, all `pass`
  (a non-pass loud-fails before emit).

## Predicate evaluation
The eleven predicates evaluate **loose for existence, strict for semantics**: `has_metric` /
`has_*_dimension` / `model_has_timestamp` are satisfied by a matching cube member *or* a plain model
column (so a cube-less project can still answer data questions), while `metric_additive` is
answerable only over a declared metric (see the `context_precondition` section above). This is why
`examples/jaffle-wren` gained a `revenue` cube — it gives the layer a declared, additive metric so
`metric_additive` is decidable. `source_introspectable` and `raw_docs_readable` use the corresponding
optional flags from `PreparedContext`, or probe raw-source files through `RawSourceContext`.
A loader that supplies no value for a raw-source flag cannot answer that predicate.

## `blast_radius` (read path)
The bound layer's owner builds the lineage DAG (`model → relationship / cube → metric / dimension`,
plus view references) **and** computes each node's downstream closure with a severity **rank** on its
own scale, supplying both in the prepared-context document. Warble computes neither: it compares a
supplied rank against an authored ceiling and decides `allow` / `escalate` / `block`, refusing
outright when no analysis was supplied. That gate is exposed as read-only analysis on the read path
and as the enforcement gate for *mutating* applies. It remains the one `provided_by: warble`
capability, on those grounds rather than on computing the closure — see `capability-model` §6/§7.1
and `blast-radius`.

---

## v0.3 — render contract (typed blocks + renderer registry)

> Closes wall-hit #2 (render blocks) the same way #1 was closed: the IR declares a
> **runtime-agnostic typed-output contract**; each runtime supplies (or overrides) a **renderer**;
> Warble ships a **default reference renderer (HTML)** so there is an out-of-box result even on a
> plain runtime. **Status:** both render flavors are implemented in the dispatcher (see §4) — the
> IR-side typed `render_blocks` contract is consumed today; the front-end `warble compile` still
> emits `render_blocks` as coarse type names + field schema (no per-runtime renderer selection at
> compile time — that is the dispatcher's job).

## The gap today
`effect.render_blocks` is just type names (`["chart","table","kpi_card"]`), and the agent returns
prose. Nothing downstream can render typed blocks. Two things are missing: (a) a **data contract**
per block type so the agent emits *structured* blocks, and (b) a **renderer** that turns those
blocks into an artifact.

## 1. Typed block contract (Warble stdlib, extensible)
`effect.render_blocks` becomes typed entries carrying each block's field schema. Warble ships a
small stdlib of block types; components may extend it.

```jsonc
"render_blocks": [
  { "type": "kpi_card",  "fields": { "label": "string", "value": "number|string", "unit": "string?", "delta": "number?" } },
  { "type": "table",     "fields": { "columns": "string[]", "rows": "row[]" } },
  { "type": "chart",     "fields": { "chart_type": "bar|line|pie|area|scatter", "x": "string", "series": "string[]", "rows": "row[]" } },
  { "type": "narrative", "fields": { "title": "string?", "text": "string" } },
  { "type": "diff",      "fields": { "path": "string?", "diff": "string" } }
]
```

The `diff` block is the stdlib block for a **mutating** component's dry-run proposal (added for
`edit_pipeline`): the target `path` and the raw unified-`diff` text, rendered HTML-escaped
inside a `<pre>` (never re-parsed as markup). It is the presentational facet of the change a reviewer
approves — it does not itself apply anything.

The `narrative` block is the stdlib text/prose block (added for `explain_change`, whose output is a
data-native explanation, not a chart). The reference renderer emits an optional `title` heading plus
the escaped `text` body (blank lines → paragraphs); it is deliberately minimal — prose, not a
rich-markdown surface. A component whose output is an explanation declares `render_blocks:
[narrative]`; because both back-ends render through `warble render`, no per-back-end renderer change
is needed.

## 2. Agent output envelope (runtime-agnostic, structured — not prose)
The renderable component returns a structured envelope of **block instances** conforming to the
contract, plus optional prose:
```jsonc
{ "blocks": [
    { "type": "kpi_card", "label": "Total customers", "value": 100 },
    { "type": "table", "columns": ["status","orders","revenue"], "rows": [["completed",67,1103], ...] }
  ],
  "summary": "…prose…" }
```

### Provenance: `verified` and per-block `definition`

Two optional additions to the envelope let a reviewer check a rendered answer against its source
instead of trusting the prose alone:

- **`verified` (envelope-level boolean, optional)** — whether the agent actually ran the query it is
  reporting on (via the `wren` CLI) versus recalling/estimating a figure. Absent means unknown, not
  false; a component whose steps always execute before rendering may set it unconditionally.
- **`definition` (per-block, optional)** — attached to a data-bearing block (typically `kpi_card` or
  `table`) to carry how the number was produced: `{ "sql": "...", "source_tables": ["..."] }`,
  plus `"filters": ["..."]` only when the answer it came from carries them. This is presentational provenance for the renderer to show alongside the
  block (e.g. an expandable "how was this computed" panel) — it does not feed back into computation
  and is not itself re-executed.

Both are additive optional fields on the existing envelope/block shapes above, not a new block type;
a renderer or consumer that doesn't recognize them ignores them.

When a render envelope crosses a future same-profile component-call boundary, it is wrapped as the
`kind: render` success variant and validated against the **callee's** block contract. A
non-rendering terminal JSON value (including the current tabular
`{columns, rows, summary, verified, definition}` shape) is wrapped as `kind: value`. The child does
not render or persist either form; only the root invocation owns those effects. The normalized
wrapper and failure vocabulary are specified in
[`component-composition`](/reference/component-composition#6-target-neutral-request-and-result-envelopes),
and are not part of the resolved v0.9 IR.

## 3. Renderer registry — `render(target, blocks[]) → artifact`
Warble owns the **contract + a reference renderer (HTML)**; runtimes register/override per target.

| target | how blocks render | provider |
| --- | --- | --- |
| `html` (**default**) | one self-contained `dashboard.html` (KPI cards, HTML tables, JS charts) | Warble reference renderer |
| `markdown` | markdown tables + text (the plain-CLI degrade) | Warble |
| `wren-genbi` | delegate to `wren genbi build/verify/open` | borrowed (wren) |
| `react` / IDE / web host (future) | native components | that runtime |

## 4. Two renderer flavors (default programmatic, prompt fallback) — **implemented**
Selected at dispatch via `warble dispatch … --render-flavor <programmatic|prompt>` (default
`programmatic`). The IR is flavor-agnostic; the flavor lives in the back-end.

- **programmatic (default)** — ✅ implemented: the emitted agent stays **fully read-only** (no
  `Write` tool) and is instructed to emit the `{ blocks, summary }` envelope as its final message.
  The back-end ships a **reference renderer** (`warble render`, `dispatcher/claude-code-cli/src/render.rs`) that
  turns that envelope → a self-contained `dashboard.html` **deterministically** (inline SVG charts,
  no clock/RNG, no external assets → same envelope ⇒ identical bytes). The two-step run is documented
  in the emitted `RUN.md`:
  ```sh
  claude -p "<data question>" --agent dashboard --output-format json > result.json
  warble render result.json --out dashboard.html
  ```
  `warble render` also unwraps the `--output-format json` result object and tolerates the model
  fencing/prose-wrapping the envelope (see `parseEnvelope`).
- **prompt fallback** — ✅ implemented (`--render-flavor prompt`): for when there is no post-step to
  run the renderer, the dispatcher bakes the block contract + "write `dashboard.html`" instruction
  into the prompt and grants the agent **scoped artifact-write**. Works in the pure file model; HTML
  is LLM-produced → non-deterministic.

## 5. Guardrail split this forces (data-write ≠ artifact-write)
Rendering writes a file, but the component is `read_only_execution`. These must be **separate
enforcement points** (see [`enforcement-seam`](/reference/enforcement-seam)):
- `data:read_only` — never mutate the warehouse (wren `strict_mode`). Unchanged.
- `artifact:write(scoped)` — may write only the output dir (the HTML). Needed **only** on the
  prompt-fallback path; the programmatic path keeps the agent read-only entirely.

## 6. Capability + loud-fail
- Component declares `required_capabilities: [render_contract]` (generic: "the declared blocks must
  be renderable"). Never names `html`/`react` — that is the target's realization.
- Compile against a target: has a renderer for these block types → render; else can degrade to
  `markdown` → warn; else → loud-fail. Same pattern as §5 / per-step-tier.

The IR names **types + data contract + the requirement** only; *how* a chart becomes pixels is the
renderer's job (Warble default HTML, or a runtime override). Contract owned; renderer borrowed/pluggable.

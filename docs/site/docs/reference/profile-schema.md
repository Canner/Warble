---
title: "Profile & component authoring"
description: "How Warble profiles and components are declared — the profile/component/IR layering, context binding, tiers, guardrails, and the render contract."
---

<!-- @generated from docs/spec/authoring.md by scripts/gen-reference.mjs — do not edit; edit the spec and re-run `npm run gen:reference` -->

This is the conceptual reference for **authoring** Warble: what a *profile* is, what a *component*
is, how they bind to a *context*, and what every field means. For the compiled output see
[`ir-schema`](/reference/ir-schema); for how required capabilities resolve against a runtime see
[`capability-model`](/reference/capability-model); for one-line term definitions see
[`glossary`](/reference/glossary). The contract and target support for one component to
invoke another mount in the same profile live in
[`component-composition`](/reference/component-composition).

Author YAML and prompt text to describe a harness: instructions, reusable behaviors, tool
requirements, and constraints. `warble compile` checks and resolves that source into IR;
a target-specific dispatcher turns it into native artifacts or a supported execution plan.
CLI file targets leave the conversation and agent loop to the coding agent. They are not a
general workflow interpreter, and a successful compile or file emission is not a successful run.

## What an authored setting guarantees

| Kind | Examples | Meaning |
| --- | --- | --- |
| Model instructions | `system_prompt`, effective `brief`, step prompt | Text supplied to the model. "Check your answer" or "retry three times" is guidance, not proof of validation or a hard retry limit. |
| Compile-time constraints | required binds, context predicates, `capability_ceiling`, guardrail `locked` | Checks on the declaration. `locked` prevents a mount override; it does not establish runtime enforcement. |
| Runtime requirements | `required_capabilities`, supported enforcement guardrails | The target must resolve requirements and apply its documented enforcement. An unsupported required safety capability fails before executable emission, rather than becoming prompt advice. |
| Descriptive/evaluation metadata | `description`, `examples`, `eval` | Discovery or evaluation inputs, not a runtime action or security gate. |

Consult [enforcement](/reference/enforcement-seam) for each guardrail's actual guarantees and limits.
In particular, `attestation_gate` currently declares an offline evaluation policy: the declaration
alone is not runtime attestation or separation of duties. Do not use it as proof of those
properties. Requiring an unavailable enforcement capability must fail, not be satisfied by
including its name in a prompt. The list named `required_capabilities` does not set criticality:
a target may explicitly degrade best-effort capabilities with a reported warning. Authors cannot
turn such an entry into a hard guarantee merely by listing it; see
[capability criticality](/reference/capability-model#3-criticality-decides-fail-vs-degrade).

Existing step order, closed conditional guards and component-call edges have limited,
target-specific realizations. This format does not promise arbitrary loops, exact tool-call
counts, persistent workflow state, or equivalent behavior across targets. A host may implement
its own control flow and tools; Warble does not add a general stateful runner for CLI targets.
Credentials, sandbox setup and execution remain runtime/host responsibilities.

## Scope boundary: authoring without a new workflow runtime

This boundary governs the harness-authoring simplification: write instructions and reusable
behaviors, inspect their effective target output, and materialize native artifacts. It adds no
general flow DSL, execution service or persistent runner. It does not retire existing backends,
invalidate separately approved target work, or reduce any existing enforcement requirement.

### Who owns the behavior

| Request | Owner and guarantee | When the selected path cannot realize it |
| --- | --- | --- |
| "Compare alternatives, then check the answer" in a prompt | The model interprets a working method; order and compliance are not guaranteed. | Show it as instruction text, never as enforced sequencing. |
| Read-only tools or a scoped write grant | The target's documented native permission mechanism or the trusted host's operation boundary enforces the supported requirement. | Reject an unsupported required safety constraint; prompt text is no substitute. |
| An exact call count, strict execution order or a hard retry limit | A documented target/host execution contract must enforce the particular requirement. | Reject the hard requirement before executable emission or runtime admission, rather than flattening it into prompt advice. |
| Authentication, session lifecycle, process isolation, cancellation and persistence | The native runtime or integrating host owns these within its existing contract. | Refuse execution when required identity, isolation or readiness evidence is absent. |

For example, "call the reviewer exactly three times" is advisory when it is only prompt text.
A caller that **requires** exactly three calls cannot use ordinary file emission as evidence of
that property. Likewise, a host's maximum admitted steps does not bound the vendor's internal
model turns. Codex composed execution already rejects unsupported model-turn and monetary caps;
see [its admission contract](/reference/component-composition#102-codex-local-admission-limits).

Warble does not infer new machine-enforced requirements from arbitrary prose. No `repeat`,
`retry` or workflow field is introduced here. Where an existing API can express a hard
requirement, its target/host must validate and enforce it or reject preparation. If there is no
such contract, the requested guarantee is unsupported: choose a suitable existing host contract
or leave that requirement unfulfilled, rather than claiming successful enforcement. Documented
best-effort capability degradation remains explicit and cannot satisfy a hard requirement.

### Deferred work, not a feature commitment

The following are outside this authoring increment, with no implied delivery date:

- Arbitrary loops, branches, joins, fan-out or a new dataflow language in profiles/composition.
- New runner state to interpret that language: workflow checkpoints, retry counters and policy,
  scheduling engines, durable workflow sessions, replay/recovery or cross-session coordination.
- New targets and a general plugin/platform system as prerequisites for ordinary authoring.

These exclusions concern **new mechanisms for this increment**. They do not cancel independent
target work, remove existing session support, disable admission limits, or replace security state
with prompt instructions. Borrowed scheduling and version-control checkpoints are not a Warble
workflow scheduler or workflow checkpoint store.

### Compatibility that remains in force

| Existing surface | Preserve | Boundary |
| --- | --- | --- |
| Claude/Codex native file emission | Native instructions, permission/discovery artifacts, versioned launch and ownership descriptors; explicit host extensions where supported | Emission does not execute or certify a conversation. Ordinary file paths do not gain general flow execution. |
| Agent SDK and Codex local | Their existing step execution, conversation resume, component isolation, admission accounting and cancellation contracts | A resumable conversation is not a durable workflow checkpoint. Support remains transport-specific. |
| Direct-session and hosted composition plans | Ordered steps, bounded repair, exact tool/dataflow identity, shared admission limits and root-only persistence obligations | The plan is `not_executed`; a compatible host must supply and verify execution. |
| Evaluation and borrowed capabilities | Existing evaluation drivers, host scheduling, approval and version-control integration | These do not authorize a general orchestration platform in the authoring layer. |

The source contracts are [component composition](/reference/component-composition),
[direct-session production](/reference/direct-session) and [enforcement](/reference/enforcement-seam).
Their limits remain binding. Preserve session/account/generation identity, replay rejection,
credential separation, tool grants, descendant cancellation and artifact provenance wherever
the selected contract requires them. Simplifying author YAML is not permission to erase that state.

### Evidence needed to reopen a deferred item

A proposal must name a concrete author task and expected result; demonstrate why existing native
target facilities and a host-owned implementation are insufficient; identify the execution/state
owner and security boundary; and account for maintenance, compatibility and verification costs.
It must then obtain a separate scope decision stating the affected targets, supported subset and
non-goals. Adding a YAML field, having an IR extension point, or appearing in a roadmap row is not
that decision. Until then, keep the current explicit limitation or refusal.

## Migrating ignored mount configuration

Non-null `components[].config` is now a compile error, including an empty object, array or scalar.
Earlier versions accepted it but ignored it completely. Remove the field to preserve the old
effective behavior. Omission and `config: null` both mean no mount configuration.

To deliberately change a declared parameter, use `bind` instead:

```yaml
components:
  - use: generate_dashboard
    bind:
      topic_default: "orders overview"
```

This is an intentional behavior change, not an automatic migration of an effective old override.
Other supported mount fields are listed in §3; a guardrail patch cannot change thresholds or scope.
Profile-level `config.capability_ceiling` remains supported and is unrelated to this retired mount
field. Removing this ignored field preserves effective behavior; the separate IR 0.9 migration below
requires recompiling cached IR.

## Inspect and materialize a harness

The author CLI provides `check`, `preview` and `build` from the project directory, initially for
plain Claude Code headless/interactive file targets. All three reuse normal compilation and native
emission. Temporary IR is an implementation detail, removed with its staging directory; no runtime
or model is started. `build --out` requires a new destination, preserving existing files.

Preview reads the exact emitted `.claude/CLAUDE.md` and `.claude/agents/*.md`, including frontmatter,
and reports generated permissions/capabilities separately. Local file/field origins describe common
instructions, component/mount brief replacement, step text and slot variants. Origins stay outside
IR and contain no discarded prompt text. A selected variant contributes only through effective
references; replaced/unselected content is not presented as emitted. Target-generated framing is
visible in the final native files. Preview must use the same target, models and slots as build.

This is not a captured conversation: vendor instructions, host policies, user turns, history and
tool definitions/results arrive later. Preview neither certifies prompt compliance nor expands
runtime enforcement. Runtime credential/provider/native-host descriptors are not accepted by this
bounded author path; authored prompts are shown verbatim. No competing fingerprint contract is
introduced; the existing backend fingerprint specification remains unchanged.

Unknown top-level profile/config fields fail on this author path with source diagnostics. Existing
low-level parser compatibility is retained. Other targets, overlays and explicit runtime bindings
continue through `compile`/`dispatch`. See [CLI reference](/reference/cli#author-commands-check-preview-build)
for flags, error guidance and the harness/component/backend author roles.

## Start small: inline behavior and optional context

A profile may omit `context` (or set it to null) when no mounted behavior requires semantic context.
`components` entries are either existing `use` mounts or inline component definitions. An inline
entry may use the full component vocabulary, or this deliberately narrow shorthand:

```yaml
profile: text-helper
components:
  - id: summarize_text
    prompt: Summarize the supplied text in one sentence.
```

The shorthand accepts only `id`, non-empty `prompt`, optional `description` and optional `tier`
(default `cheap`). It expands to one step named `respond` and a locked `read_only_execution`
guardrail; everything else is the full component's own default (see
[Defaults and derived values](#defaults-and-derived-values)): `type: analytical`,
`realization_kind: skill`, `binding_mode: runtime_selected` (used only when a context is bound),
`trigger: {kind: one_shot}`, the derived `llm:<tier>` capability, and no effect (no render blocks,
outcome `none`). Native Claude Code grants Read for this shape, not data or write tools. Prompt requests to avoid tools remain instructions rather than permission changes.
A full component states its own guardrails and anything that departs from those defaults: the
shorthand does not infer permissions for additional fields. Unknown shorthand fields, combined `use`/inline definitions,
duplicate mount IDs and unknown mount fields fail instead of being silently ignored.

The same shorthand works in an extracted `components/<id>/component.yml`. Moving between inline,
extracted shorthand and its equivalent full form preserves IR and target behavior. Full steps
accept exactly one non-empty `prompt` or `prompt_ref`; inline definitions reject mount-only `entrypoint`, `bind`, `config`, and `tier_overrides`
(extract the component and use a mount for those). References stay relative to the declaring
file's directory and retain the existing escape/symlink restrictions. Inline-only or locally
resolved CLI projects need no Hub fetch; explicit Hub selection remains available.

Context omission emits null root/component bindings in IR 0.9. It never creates an external
locator, checked schema or parse-success claim. Context requirements, predicates and project
placeholders fail when context is missing. A `source: runtime-injected` parameter is supplied by
the runtime and does not itself require a context binding; context-free native file targets
currently reject it because they do not supply runtime parameter values. An explicit external context keeps
its existing meaning and still cannot satisfy predicates it cannot answer. Data profiles retain
their behavior after recompilation; cached IR 0.8 requires regeneration with matching readers.

Context-free CLI support is currently bounded to single-step, one-shot analytical skills with a
locked read-only guardrail, LLM capabilities and no data requirements, conditional/component
calls, borrowed actions or output effects. Native Claude Code headless and interactive targets
support that shape. Other shapes/targets refuse before output; no runner is added. See the
[tutorial](/getting-started/first-profile) for extraction and real prepared context.

---

## 1. The mental model: `Profile = Harness + optional Context`

A Warble agent declares behaviors and any context they need:

- **Harness** — *which behaviors* the agent has (the components it mounts) and how they're configured.
- **Context** — what those behaviors operate over, supplied through a prepared, raw-source,
  external or host-defined binding.

A **profile** declares a Harness and optionally binds it to a Context. A **component** is one reusable behavior ("data verb")
that knows *what shape* of context it needs but never names a concrete dataset. The concrete binding
lives only in the profile. That separation is what makes components reusable and shareable.

### Three layers — put each field in the right place

| Layer | Holds | Analogy |
| --- | --- | --- |
| **Component** (`component.yml`) | the contract + defaults + requirements — **no concrete context binding or instance bind values** | a function signature / a dbt package |
| **Profile** (`profile.yml`) | optionally binds a Context + declares inline components or library mounts + supplies binds and supported mount fields + one `system_prompt` shared by every mount | the call site / dbt vars |
| **IR** (compiler output) | `resolved(component ⊕ supported mount fields ⊕ context)` | the compiled call |

Iron rule: a component never contains a concrete binding like `analytics.orders` — that belongs to
the profile. The component only declares *"I need a context of this shape."*

```
profile.yml + components/*/ + context/binding.yml
        │
        ▼  warble compile
      ir.json     ← resolved(component ⊕ profile ⊕ context)
        │
        ▼  warble dispatch --target claude-code:headless
   .claude/agents/…  ← a runnable agent
```

---

## 2. Component — a reusable behavior

A component is a **directory** (declarative manifest + prompt templates + optional eval):

```
components/<name>/
├── component.yml        # the manifest — all authoring fields (pure data; portable)
├── steps/               # one prompt template per LLM step (may contain {{placeholders}})
│   └── <step>.md
└── eval/                # optional: eval templates + golden fixtures
```

`component.yml` is pure data. The current manifest schema has no field for a hook or sibling code
file; a hook-related field is rejected as unknown. Imperative runtime integration is not an
authoring surface of the current component manifest.

### `component.yml`, field by field

Fields marked **[spine]** exist on every component (stable across types); **[type]** are
type-specific. Several have defaults, and the `llm:<tier>` capabilities are derived — see
[Defaults and derived values](#defaults-and-derived-values) — so a component writes only what
departs from them. The smallest complete component is:

```yaml
id: answer_data_question
llm_steps:
  - { name: answer, tier: strong, prompt_ref: steps/answer.md }
guardrails: [read_only_execution]
required_capabilities: [sql_execution:read_only, semantic_introspection]
```

Real example — the canonical Hub `generate_dashboard` analytical component
(`hub/components/generate_dashboard/`), with the defaults it relies on noted in comments:

```yaml
# ── identity & type [spine] ──
id: generate_dashboard
# type: analytical (default)     # analytical | assertive | mutating | constitutive | orchestrating
# realization_kind: skill        # derived from type; skill | tool | gated-tool

# ── context requirements (a shape, NOT a binding) [spine] ──
# binding_mode: runtime_selected (default)   # runtime_selected | pinned
context_requirements:            # human-readable shape strings; free text, not compile-validated
  - "a wren project (semantic layer) to build dashboards over"
# No context_precondition: the dashboard orchestrates verified answers; the answer callee resolves
# each panel question against its own semantic context.

# ── inputs the profile must / may supply, or the runtime injects ──
params:
  - { name: topic_default, bind: optional, default: "overview" }   # profile-bound
  - { name: connection,     source: runtime-injected }              # runtime-injected; not in git

# ── behavior fields (a profile may apply only the supported mount fields) [spine] ──
llm_steps:
  - { name: plan_dashboard, tier: strong, prompt_ref: steps/plan_dashboard.md, produces: dashboard_plan }
  - { name: compose_layout, tier: cheap,  prompt_ref: steps/compose_layout.md,
      consumes: [dashboard_plan], produces: dashboard,
      component_calls: [{ alias: answer, component: answer_query }] }
# trigger: { kind: one_shot } (default)   # one_shot | scheduled | event
guardrails:
  - read_only_execution                   # a bare name is a locked guardrail
  - { name: artifact_write, scope: "." }  # locked too: no `overridable: true`
required_capabilities:                    # llm:strong and llm:cheap are derived from the steps
  - render_contract
  - artifact_write
  - llm:per_step_tier

# ── files the component needs on disk at run time [optional] ──
assets:
  - path: themes/dark.css

# ── prompt positions chosen at dispatch, not at compile [optional] ──
slots:
  - name: verification
    variants: { base: fragments/verification.md, terse: fragments/verification.terse.md }
    default: base

# ── output [effect: render blocks + typed outcome] ──
effect:
  render_blocks: [chart, table, kpi_card]
  # outcome: { kind: none } (default)    # none | assertion | mutation | dispatch

# ── evaluation [spine] ──
eval:
  template_ref: eval/
  metrics: [answer_relevance, chart_appropriateness]
```

| Field | Meaning | Who sets / changes it |
| --- | --- | --- |
| `id` | the component's single identity: what a profile mounts with `use:` and the action name the agent exposes. The IR's `verb` key is derived from it. `verb` is accepted in `component.yml` only as a deprecated alias that must equal `id` — a differing value is a compile error; omit it in new components | component author |
| `type` | one of the five shipped component families (see §5). Optional, default `analytical` | component author |
| `realization_kind` | how it connects to the LLM: `skill` (in-loop instructions), `tool` (its own tier-bound call), or `gated-tool` (tool + approval gate). Optional: derived from `type` when omitted (§5); an authored value wins, and a profile mount may replace either | author (profile may override) |
| `binding_mode` | optional, default `runtime_selected`. `runtime_selected` (interactive — target chosen at query time) or `pinned` (needs a fixed target, e.g. a monitor). `pinned` is realized by a `bind`-family param plus a `context_precondition` referencing it via `$param:<name>` (§2.1) — the component author wires the two together; `binding_mode` alone is descriptive, not enforced | intrinsic to the component |
| `context_requirements` | human-readable shape strings — what shape of context this needs, in prose. Free text; **not** compile-validated (Hub/docs discoverability only) | author |
| `context_precondition` | structured predicates `{ predicate, args? }`; `predicate` must be one of a **closed 11-name vocabulary** (§2.1). An `args` value may be `"$param:<name>"`, resolved against the component's own effective binds before evaluation (§2.1). Compile validates vocabulary membership and evaluates each predicate against the bound context through the injected `ContextLoader` — see §2.1 | author |
| `params[].bind` / `params[].source` | `bind: required` → the profile MUST supply it; `bind: optional` → may, with `default`; `source: runtime-injected` → supplied by the runtime at dispatch/run time, never committed to git. Exactly one of `bind`/`source` per param — declaring both or neither is a compile error. Every `bind`-family param's **effective value** (mount-supplied, else `default`) is carried in the IR's additive `binds` facet — see [`ir-schema`](/reference/ir-schema#binds) | profile supplies binds; runtime supplies injected params |
| `llm_steps[]` | ordered steps; each declares a `tier` + prompt template + named I/O (`consumes`/`produces`) + optional `conditional`/`when` (§6.2.1) + optional `capabilities`/`produces_exclusive` (§6.2.2) + optional same-profile `component_calls` (§6.2.3) | author (profile may override tiers) |
| `llm_steps[].conditional` | `true` → the step only runs when its `when` guard holds. Optional: a declared `when` implies `true`; otherwise it defaults to `false`. `conditional: true` with no `when` is a compile-time loud fail (v0.3+), and so is `conditional: false` beside a `when` — see §6.2.1 | author |
| `llm_steps[].when` | `{ guard, target }` — the closed-vocabulary guard deciding whether the step runs (§6.2.1). Declaring it makes the step conditional; required whenever `conditional: true` | author |
| `llm_steps[].capabilities` | a subset of the component's own `required_capabilities`, naming only the ones this step actually uses. Omitting it keeps today's behavior — the step is treated as needing the component's whole `required_capabilities` set. Naming a capability outside that set is a compile-time loud fail naming both the step and the capability — see §6.2.2 | author |
| `llm_steps[].produces_exclusive` | `true` marks this step's `produces` artifact as writable only by the step that produced it — a provenance marker on the artifact, not a runtime lock (§6.2.2). Defaults to `false` | author |
| `llm_steps[].component_calls` | step-local `{ alias, component }` authorization; aliases and mounted targets are static and compile-validated, while `prompt_ref` decides when and how often to call (§6.2.3) | author |
| `trigger.kind` | what starts it (see §7). Optional, default `one_shot` | author |
| `guardrails[]` | declared constraints; `locked: true` cannot be weakened by a profile (see §4). A profile patch can change only `locked` on an unlocked guardrail. **The key is required** — the list is the component's explicit safety statement, and no guardrail is ever inferred from `type`. An entry may be a bare name (`- read_only_execution`), meaning a locked guardrail with no scope or threshold | author locks; profile may patch an unlocked guardrail's `locked` value |
| `guardrails[].overridable` ↔ `.locked` | optional; a guardrail that declares neither is locked. `overridable: true` normalizes to `locked: false`; agreeing values on both is fine, conflicting values are a compile error. The IR always resolves and emits only `locked` — it's the single source of truth downstream | author |
| `required_capabilities` | what the component needs of its runtime (see §8). Each `llm:<tier>` its steps use is derived and need not be listed | author |
| `borrowed_actions` | external actions it uses (notify, ticket, …), borrowed from the runtime. Optional, default empty | author |
| `effect` | optional; when omitted, no render blocks and an outcome of `none` | author |
| `effect.render_blocks` | the typed output blocks it produces (see §6.3). Optional, default empty | author |
| `effect.outcome.kind` | its side-effect kind: `none` / `assertion` / `mutation` / `dispatch` (stable 4-value union; type-specific facets like `verdict_type`/`target`/`routable_scope` may ride on top — parsed, but not yet consumed by the MVP analytical back-ends). Optional, default `none` | author |
| `eval` | `{ template_ref, metrics: [...] }` — structured eval config; present only when authored | author |
| `brief` | optional free-form text, shared across every step of this component (see below) | author (profile mount may replace it wholesale, §3) |
| `description` | optional one-or-two-sentence statement of what this component is *for* — written for whoever is choosing between components, not for the agent running one (see below) | author |
| `examples` | optional list of example requests this component is the right destination for | author |

#### Defaults and derived values

Every field below may be left out of `component.yml`. Compile fills it in, and the IR carries the
filled-in value exactly as if it had been written, so an omitted field and its explicit spelling
compile to the same IR. Every explicit spelling stays valid.

| Field | When omitted | Notes |
| --- | --- | --- |
| `type` | `analytical` | |
| `realization_kind` | derived from `type`: `analytical`/`orchestrating` → `skill`, `assertive` → `tool`, `mutating`/`constitutive` → `gated-tool` | An authored value wins; a profile mount's `realization_kind` wins over both. A `type` outside this table must declare it |
| `binding_mode` | `runtime_selected` | |
| `trigger` | `{ kind: one_shot }` | |
| `effect` | `{ render_blocks: [], outcome: { kind: none } }` | Each half defaults on its own |
| `params`, `context_requirements`, `context_precondition`, `borrowed_actions`, `required_capabilities` | empty | |
| `llm_steps[].conditional` | `true` when the step declares `when`, else `false` | `conditional: false` beside a `when` is a compile error |
| `guardrails[]` entry | a bare name, or a mapping declaring neither `locked` nor `overridable`, is locked | The `guardrails` key itself stays **required**. No guardrail is ever inferred from `type` or anything else |
| `llm:<tier>` in `required_capabilities` | derived: one entry per distinct effective step tier (after a mount's `tier_overrides`), in first-appearance step order, appended after the declared entries when not already declared | The IR carries them and `capability_ceiling` checks them. Capabilities a node's *shape* implies — `llm:per_step_tier`, `scheduler`, `event_bus`, `render_contract`, `version_control`, `write_authz`, `context_write_authz` — are **not** derived: declare them as before (§8) |

> **Compatibility.** Deriving `llm:<tier>` changes what an existing source compiles to in two
> cases. A component that used a tier without declaring `llm:<tier>` now carries it in the IR, and
> so does a component whose mount `tier_overrides` moves a step to a tier it never declared. Either
> way a profile with a `capability_ceiling` that omits that tier, which compiled before, is now
> refused: add the tier to the ceiling.

> **Compiler coverage.** The compiler resolves and validates every field shown above, including
> `context_precondition`, `params[].source`, `llm_steps[].conditional`/`when`, the `guardrails`
> `locked`/`overridable` normalization, and `eval`. `manifest` is **not** an authoring field at
> all — it's a projection `warble manifest` derives from the compiled IR, never written in
> `component.yml`. `component.yml` is also checked with `deny_unknown_fields` (this check applies to
> `component.yml` only, not `profile.yml` / `context/binding.yml`): any field the
> schema doesn't recognize is a **compile-time loud fail**, never silently ignored. See
> [`ir-schema`](/reference/ir-schema) for the exact resolved shape and the full compile-time-checks
> table.

#### `brief` — authored framing shared across every step

A component's steps (`steps/*.md`) each carry their own free-form prompt, but there was previously
no place to put framing that all of them share — role, purpose, audience ("you serve business
users who don't write SQL; confirm the metric definition before answering"). `brief` is that place:
one optional free-form string on the component, rendered with the same `{{project}}` /
`{{project_name}}` placeholder substitution as step prompts and emitted onto the IR node (not
per-step, see [`ir-schema`](/reference/ir-schema)). Every back-end that assembles a system prompt
places it in the same spot: after the machine-generated preamble, before the body — on the driver
*and* on every subagent, since its whole point is framing shared by all of them.

`brief` frames **one** behavior. Framing that every mounted component needs belongs on the
profile's [`system_prompt`](#system_prompt--profile-level-framing-for-every-component) instead,
which is merged ahead of this text rather than replacing it.

```yaml
id: answer_query
brief: |
  You are a senior data analyst serving business users who don't write SQL. Their questions are
  often ambiguous about exactly what they mean — confirm the metric definition before answering.
```

**Authoring rule (the drift guard):** `brief` holds framing shared by all steps; `steps/*.md` holds
what is specific to one step. If a sentence is only needed by one step, it does not belong in
`brief` — otherwise `brief` gradually absorbs the step prompts and the two surfaces stop meaning
anything distinct.

**Do not conflate the fields that all sound like "what this component is":**

| Field | Reaches the model? | Drives |
| --- | --- | --- |
| `context_requirements` | No — free text, humans/Hub discovery only | Nothing at runtime; documentation only |
| `description` + `examples` | Only as metadata a *selector* reads | Whether this component is **chosen** for a request |
| `brief` | Yes — assembled into the system prompt every turn | The subagent's *behavior* once it is running |

#### `description` / `examples` — what the component is for

`brief` frames how the steps run, for an agent that is already running them. `description` answers a
different question, asked by someone who has not chosen yet: *should this request go here at all?*
Its readers are all selectors — the runtime's own agent selection (Claude Code matches on the emitted
frontmatter `description`), the emitted scope inventory, and a remote agent reading a published skill
list over a protocol like A2A.

```yaml
id: explain_change
description: >-
  Explain why a metric moved: decompose the change across time and the dimensions that drive it,
  then report the contributing drivers as a narrative. Use it for causal "why did this move"
  questions, not for retrieving the number itself.
examples:
  - "Why did revenue drop last month?"
  - "Which regions explain the spike in refunds?"
```

**Write the boundary, not just the behavior.** Every analytical component in a data profile can be
described as "answers questions about the data", and a selector cannot act on that. The closing
clause — what this component is *not* for — is the half that discriminates.

**These are the one thing the back-end cannot synthesize.** With no `description`, back-ends fall
back to a line derived from the IR shape (`analytical skill that renders no render blocks (outcome:
none)`), which states what the component *is* and nothing about when to send work to it.
For context-free native Claude Code files, the fallback is the neutral “Follow the authored
instructions for this component.” Neither fallback makes selection work. Supply a `description`
that explains when to delegate to the component; a prompt's first line is not a substitute for
that boundary.

**Entry agents only.** A back-end applies `description` to the agent that *is* the component,
including the driver of a per-step-tier split. A step is not a destination a selector may choose, so
lending it the component's purpose would advertise it as an entry point.

**No placeholder substitution**, unlike `brief` and step prompts: a description that only makes sense
once a project is bound cannot serve a skill list published to other agents. A `{{...}}` placeholder
in either field is therefore a **compile-time loud fail** rather than text that ships unrendered.

**`examples` requires `description`.** Every consumer reaches the examples through the description —
appended to it for a target whose agent format has no examples concept, or projected beside it for one
that does — so examples alone would be silently dropped. That is also a compile-time loud fail.

**Where an authored purpose stops.** A back-end applies it to the agent that *is* the component, and
to nothing inside it: a per-step subagent and a context-isolation child both keep a synthesized,
internally-scoped line. The isolation child is the case that matters most — it holds the tools its
parent deliberately does not, so advertising it with the component's purpose would offer a walled
interior as an equal destination.

**These change eval numbers**, for the same reason `brief` does — see the note below.

**Token cost is N+1×.** `brief` is emitted into the driver and every subagent, every turn — keep it
to a few sentences (guidance, not a hard limit).

**`brief` changes eval numbers.** It is part of the compiled artifact; "framing doesn't affect
logic" is false for LLMs. Changing a component's `brief` invalidates prior `execution_accuracy` /
`tier_cost_pareto` eval runs for that component, the same way changing a `steps/*.md` prompt would.

**Compatibility.** `component.yml` is parsed with `deny_unknown_fields`, so adding `brief` to a
component is backward compatible for a current warble binary, but that component will **loud-fail
on an older binary** that doesn't yet recognize the field — see `CHANGELOG.md`.

#### `slots` — a position whose wording is chosen at dispatch

Everything above is finished at compile time: the IR carries the exact string the model will see. A
slot is the exception. It names a position the author chose, supplies alternative wordings for it,
and optionally a condition that removes it entirely — and it leaves the choice between those
wordings to dispatch.

Two needs drive it, and one wording cannot serve both. The same instruction often has to be phrased
differently depending on which model is bound; and an instruction describing a runtime feature must
**vanish** when that feature is switched off, because telling a model to use a tool it was not given
is worse than saying nothing at all.

```yaml
slots:
  - name: verification
    variants:
      base:  fragments/verification.md
      terse: fragments/verification.terse.md
    default: base                       # required
    present_when: verification_enabled  # optional
```

Reference it from any of this component's prompt text — a `steps/*.md` body, or the `brief`:

```markdown
Answer the question, then: {{ slot.verification }}
```

**The syntax is deliberately not `{{project}}`'s.** Those are *value* substitutions; a slot is a
*position*. Sharing one syntax would make `{{ slot.verifcation }}` indistinguishable from a mistyped
placeholder, which is exactly the mistake that must not reach a model silently. `slot.<name>` is
Jinja-native attribute access, so if the renderer is ever swapped for a real template engine, no
authored file has to change.

| Field | Meaning |
| --- | --- |
| `name` | The name used as `{{ slot.<name> }}`. Must match `[a-z_][a-z0-9_]*`, since a name outside that shape could never appear in a reference. Unique across the whole project — a profile-level slot may not reuse a component-level name |
| `variants` | Map of an **opaque** key to a file reference. Warble neither interprets, validates, nor orders these keys |
| `default` | Which variant applies when the host's selection rules match none. Required, and must name one of `variants` |
| `present_when` | Optional runtime condition; when it does not hold the slot is removed rather than filled |

**Variant keys mean nothing to Warble.** They are labels the host chooses, and the mapping from a
bound model to a key lives in the host's own dispatch fragment. This is what lets wording vary per
model while Warble itself holds no model knowledge.

**Every variant reaches the IR; none is selected at compile.** A reader of the IR can therefore see
every wording the model might receive without running anything. Variant files are resolved by the
same rule as `prompt_ref` (relative to the declaring directory, no `..`, no absolute path, must
exist) and take the same `{{project}}` / `{{project_name}}` substitution as a step body.

**Both directions are compile errors.** Referencing a slot that is not declared fails, and declaring
one that no prompt text references fails. The first catches the typo; the second catches wording
that would never be shown. Compile also refuses a slot with no variants, a `default` naming no
variant, and a duplicate slot name.

**`present_when` is not `when`.** `llm_steps[].when` is a closed guard vocabulary for whether a step
runs; this is a condition on whether a piece of text appears. Reusing the word would suggest they
share semantics.

**These change eval numbers**, for the same reason `brief` does — a variant is part of the compiled
artifact.

#### `assets` — files the component needs on disk

Some behaviors are mostly files rather than prompt: a themed document generator ships a stylesheet
per theme plus templates and reference material; a project scaffold ships a whole source tree. A
component directory is only known to compile through `component.yml` and the files those fields
reference, so anything else it needs simply does not travel — the agent's working directory never
receives it.

`assets:` declares those files. **Paths only:**

```yaml
assets:
  - path: themes/dark.css
  - path: templates/basic.md
```

Compile resolves each path by the same rule as `prompt_ref` (relative to the component directory,
no `..`, no absolute path, must exist) and computes the file's content hash and size, emitting one
manifest entry per asset:

```jsonc
"assets": [
  { "path": "themes/dark.css", "hash": "sha256:9869fecc…", "bytes": 22 }
]
```

**You cannot author `hash` or `bytes`.** Writing either is a compile error, not a value that gets
replaced. A hash an author typed is a claim about file content that nothing keeps true, and
accepting one — even to overwrite it — would leave the author believing the field means something.

**Asset content does not enter the IR.** This is the deliberate line between an asset and a slot
variant: a variant is prompt text, so it is read into the IR and composed into a prompt; an asset
is a file that must exist on disk when the component runs. Carrying dozens of stylesheets, or any
binary, in every compiled IR is not worth it. `bytes` is there so a consumer can estimate the cost
of landing them before doing it.

**How assets land is the target's choice** — copied, symlinked, or pre-baked into an image. The IR
states only what is needed and what its content fingerprint is.

**The hash is content identity, not a version.** It says nothing about newer or older, and it
deliberately mirrors how freshness is already defined elsewhere in the spec. Do not read ordering
into it.

#### Template syntax — the three recognised forms, and nothing else

Prompt text supports exactly three `{{ … }}` forms:

| Form | Becomes |
| --- | --- |
| `{{project}}` | the bound project path, at compile |
| `{{project_name}}` | its basename, at compile |
| `{{ slot.<name> }}` | left for dispatch to fill from the slot's variants |

Surrounding whitespace is ignored, so `{{project}}` and `{{ project }}` are the same thing.

**Anything else is a compile error**, in every prompt-text surface — a `steps/*.md` body, a
component `brief`, a mount `brief`, a profile `system_prompt`, and a slot variant. That includes
an unknown name (`{{ topic }}`), a malformed slot name (`{{ slot.Verification }}`), and both
template statement and comment delimiters (`{%`, `{#`).

**Single braces are untouched**, which is what makes this rule cheap. A prompt teaching a model to
emit JSON — `Reply with { "answer": … }` — needs no escaping and never has. Every in-repo prompt
already used single braces, so this rule was introduced with a measured blast radius of zero.

**Why it is an error rather than passed through.** An unrecognised `{{foo}}` used to survive
verbatim into the prompt. A real template engine would treat it as an undefined variable and render
it empty or raise instead — so the incompatibility already existed, and the day the renderer is
swapped it would have silently blanked out prompt content at run time. Refusing these forms now is
what makes that swap a genuine no-migration change. The immediate benefit is that a typo'd slot
name is caught at compile instead of reaching a model as literal text.

**Known limitation: a literal `{{` cannot currently be written.** There is no escape sequence,
because there is no template engine to escape for — the substitution is a plain string replacement.
If you need to show a model doubled braces (teaching it to write templates, say), that is not
expressible today; say so on an issue rather than working around it, since the fix belongs with
whatever renderer replaces the current substitution.

An unterminated `{{` with no closing `}}` is left alone rather than reported: nothing there can be
read as a reference, and guessing where the author meant it to end would invent an error about text
they never wrote.

### 2.1 `context_precondition` predicate vocabulary

`context_precondition[].predicate` must be one of exactly eleven names — an unknown predicate is a
compile-time loud fail.

#### Authoritative predicate table

| Predicate | What it asks |
| --- | --- |
| `mdl_parseable` | Whether the adapter reports the bound context as parseable. |
| `has_metric` | Whether `ContextLoader.metrics()` is non-empty. |
| `has_queryable_dimension` | Whether `ContextLoader.dimensions()` is non-empty. |
| `has_time_dimension` | Whether `ContextLoader.time_dimensions()` is non-empty. |
| `has_groupable_dimension` | The same current check as `has_queryable_dimension`: whether `dimensions()` is non-empty. |
| `metric_additive` | Whether a declared metric is additive. |
| `model_has_timestamp` | Whether a model has a timestamp. |
| `lineage_resolvable` | Whether the adapter's lineage graph reports `resolvable`. |
| `wren_project_exists` | The same current coarse check as `mdl_parseable`: `ContextLoader.is_parseable()`. |
| `source_introspectable` | On `RawSourceContext`, whether parsed `schema.json` has any table with at least one column; on `PreparedContext`, the optional `source_introspectable` flag supplied by the host. |
| `raw_docs_readable` | On `RawSourceContext`, whether `docs/` contains at least one regular file; on `PreparedContext`, the optional `raw_docs_readable` flag supplied by the host. |

Each entry may carry an optional `args` map (predicate-specific, e.g. a metric/dimension name). An
`args` value may instead be a **bind reference**, `"$param:<name>"`, naming one of the component's
own `params[]` entries: compile substitutes it with that param's effective value (the profile
mount's supplied bind, or else the param's declared `default` — see §3) before evaluating the
predicate. `$param:<name>` naming a param the component doesn't declare is a compile-time loud
fail; a declared param with no effective value makes the precondition **unanswerable** rather than
evaluating against nothing. This is how `binding_mode: pinned` becomes real: a `monitor_freshness`
component pins its target model by declaring `params: [{ name: model, bind: required }]` and
`context_precondition: [{ predicate: model_has_timestamp, args: { model: "$param:model" } }]` —
mounting it against a timestampless (or nonexistent) model is now a compile-time loud fail instead
of a silent pass.

Compile checks that the predicate name is a member of this vocabulary and evaluates it against the
bound context through the injected `ContextLoader`. A predicate that is answerable-and-false, or
unanswerable in the bound context, is a loud compile fail. `metric_additive` is unanswerable when
no declared metric exists. `source_introspectable` and `raw_docs_readable` are answerable only when
the context loader supplies their values, either from raw-source probes or prepared host flags.
For those two probes, `Some(true)` means pass, `Some(false)` means answerable-and-false, and `None`
means this adapter cannot answer the raw-shape question. Both non-pass outcomes abort compilation,
but they produce distinct failure classes.
`metric_additive` is existential by default and pinnable via `args: { metric: … }`.
`model_has_timestamp` follows the same shape: existential by default (passes iff any declared model
has a timestamp), pinnable via `args: { model: <name> }` (declared-with-timestamp → pass,
declared-without → fail, not declared → unanswerable).

---

## 3. Profile — bind a Harness to a Context

A profile does exactly two things: **bind a Context** and **mount components** (supplying their
required binds and supported mount fields). A profile has no control flow — no `if`, no loops, and
no scheduled edges between components. Same-profile composition adds static step-level call
authorization, not profile control flow; it is specified separately.

Minimal data-bound profile (`examples/render-demo/profile.yml`) — mount one component, inherit its defaults:

```yaml
profile: render-demo

context:
  project: ./context/binding.yml   # indirection to the bound wren project

components:
  - use: dashboard                 # mount the `dashboard` component as-is
```

A profile derived from `examples/demo-agent` that intentionally overrides its default:

```yaml
profile: orders-analytics

context:
  project: ./context/binding.yml

components:
  - use: generate_dashboard
    bind:
      topic_default: "orders overview"   # supplies a declared bind-family param
  - use: answer_query
    entrypoint: false                     # callable by the dashboard, not independently advertised
```

The full mount-entry vocabulary (`components[]`):

| Field | Meaning |
| --- | --- |
| `use` | which component to mount, by `id` — resolved against Local and Hub component sources (§3.1) |
| `entrypoint` | whether this mount may be selected as direct/session entry; defaults to `true`. `false` keeps it callable through authorized component edges while excluding independent entry |
| `bind` | supplies values for the component's `bind`-family params (both `required` and `optional`) — a pinned target, scope, … . An unsupplied `bind: optional` param falls back to its declared `default`; missing with no `default` leaves it without an effective value (only safe if nothing references it via `$param:`, see §2.1). Every effective value — supplied or defaulted — reaches the IR's additive `binds` facet |
| `config` | non-null values are rejected because this legacy field was previously ignored; remove it to preserve behavior or deliberately use `bind` for declared parameters. Null equals omission; profile-level `config.capability_ceiling` is unaffected |
| `tier_overrides` | overrides an individual step's `tier`, e.g. `{ compose_layout: strong }` |
| `realization_kind` | replaces the component's realization kind, whether authored or derived from its `type` |
| `guardrails` | map of guardrail name to a patch containing only `locked`; attempting to patch a component guardrail that is locked is a compile error |
| `brief` | replaces the mounted component's own `brief` **wholesale** — never merged. Absent on the mount, the component's own `brief` (if any) is used unchanged; present on the mount, it fully replaces the component's `brief` (even to the empty string), and there is no trace of the component's own text in the IR |

The composition contract's optional `entrypoint` field separates direct/session entry from
callee-only mounts. It is documented in
[`component-composition`](/reference/component-composition#3-entry-eligibility-is-not-call-eligibility).
The Agent SDK target executes eligible composed shapes. Codex local composed `orchestrate` also
executes the read-only first slice with explicit component-owned bindings and its call/step/deadline
limits; reachable context preconditions require a verified prepared-context binding. File, Vercel,
and Codex interactive
targets retain the field but wall-hit before execution. See the composition contract §10.2 for
Codex eligibility and §12 for the target support matrix.

#### `system_prompt` — profile-level framing for every component

A profile may author one `system_prompt`, and it reaches **every** component it mounts:

```yaml
profile: system-prompt-demo-smoke

context:
  project: ./context/binding.yml

system_prompt: |
  You are the {{project_name}} assistant. Two house rules apply to everything you do, whichever
  behavior is running:

  - Answer only from what the bound project actually contains. If it is not there, say so instead
    of guessing.
  - State any assumption you had to make before giving your answer.

components:
  - use: restate_question
  - use: answer_question
```

This is the place for framing that belongs to the **harness as a whole** rather than to any one
behavior: who the agent is, what it declines, the conventions every behavior follows. A component's
[`brief`](#brief--authored-framing-shared-across-every-step) frames one behavior; `system_prompt`
frames all of them. Without it, the only way to say something to every component is to repeat it in
every mount's `brief`.

**It composes with `brief`; it does not replace it.** The two are separate layers:

| Authored | Component's compiled `brief` |
| --- | --- |
| neither | *(no `brief` key — unchanged from before this field existed)* |
| `system_prompt` only | the `system_prompt` |
| `system_prompt` + a `brief` | the `system_prompt`, a blank line, then the brief |

A mount `brief` still replaces the *component's own* brief wholesale (§3, mount table) — it does
not stand in for the profile's framing, which sits above it either way. `brief: ""` on a mount
therefore still blanks the component's own text, leaving the shared framing alone.

`system_prompt` takes the same `{{project}}` / `{{project_name}}` substitution as a `brief` and a
step prompt. An **empty** `system_prompt` contributes nothing — it cannot put an empty `brief` onto
a component that has none.

**It lands in the per-component `brief`, not in a new IR field.** The compiler merges the two, so
the IR shape is unchanged and every back-end that already reads `brief` picks the framing up with
no changes. The cost of that: the IR does not record which half came from where. Codex local
composed `orchestrate` includes each component's compiled `brief` in that component's own step
prompts; its ordinary transport paths do not read `brief`.

**Token cost is the same N+1× trap as `brief`, multiplied by every mount.** The text is emitted
into the driver and every subagent of every component, every turn. Keep it to house rules; anything
that only one behavior needs belongs in that component's `brief`.

**It changes eval numbers**, for exactly the reason a `brief` does — it is part of the compiled
artifact, and "framing doesn't affect logic" is false for LLMs. Adding or editing a profile's
`system_prompt` invalidates prior `execution_accuracy` / `answer_quality` numbers for every
component it mounts.

**Neither direction is signalled.** `profile.yml` is not parsed with `deny_unknown_fields` (§2),
so an unknown top-level key is silently dropped rather than refused. That cuts both ways here: an
older binary silently ignores a `system_prompt` you did author, and a profile that happened to
carry an unrelated `system_prompt:` key before this field existed starts being honored by the first
binary that understands it. Neither case produces a warning, because the compiler cannot tell a
typo from a key it has not learned yet.

`examples/system-prompt-demo` is the reference project: two components, one with its own `brief`
and one without, so the compiled IR shows both rows of the table above.

#### `slots` — profile-level positions chosen at dispatch

A profile declares slots the same way a component does (see
[`slots`](#slots--a-position-whose-wording-is-chosen-at-dispatch) above, which covers the mechanism,
the syntax, and the field table). The difference is only which prompt text they belong to: a
profile's slots are referenced from its own `system_prompt`, and a component's from that
component's steps and `brief`.

```yaml
profile: orders-analytics
context:
  project: ./context/binding.yml
system_prompt: |
  You are an analytics assistant for {{project_name}}.
  {{ slot.plan_mode }}
slots:
  - name: plan_mode
    variants:
      on:  fragments/plan_mode.md
      off: fragments/plan_mode.off.md
    default: off
    present_when: plan_mode_available
components:
  - use: answer_query
```

Variant paths resolve against the **profile's** directory, which is the project directory — the
same shared rule, with the base being whatever owns the declaration.

**Each layer is checked against its own text.** A component slot referenced only from the profile's
`system_prompt` is an error, and so is a `system_prompt` reference to a component's slot. This is
not a limitation to work around: the two layers exist because framing that belongs to the harness
as a whole is a different thing from framing that belongs to one behavior, and a reference that
crosses the boundary means the text is in the wrong place.

**Slot names may not collide across the two layers.** A profile slot sharing a name with any
mounted component's slot is a compile error rather than one shadowing the other. Shadowing would
need a precedence rule, and this area already has one wholesale-replacement rule — a mount's
`brief` replacing a component's — so a second rule with different semantics is how authors end up
guessing which text won.

**In the IR, profile slots are a top-level `slots` array**, not copied onto each component node.
Because names are unique project-wide, a consumer can still resolve any `{{ slot.<name> }}` against
a single flat table.

**The same silent-failure caveat as `system_prompt` applies.** `profile.yml` is *not* parsed with
`deny_unknown_fields`, so a `slots:` block indented under the wrong key is dropped without a
warning and the profile compiles as though you had never written it. If a slot you authored is not
in the compiled IR, check the indentation before anything else.

#### `capability_ceiling` — an authorization ceiling on mounted components' capabilities

A profile may declare `capability_ceiling` inside its own `config:` block, as a list of capability
strings:

```yaml
profile: orders-analytics

context:
  project: ./context/binding.yml

config:
  capability_ceiling:
    - render_contract
    - artifact_write
    - component_invocation
    - sql_execution:read_only
    - llm:per_step_tier
    - llm:strong        # derived from the components' step tiers, and still checked
    - llm:cheap

components:
  - use: generate_dashboard
  - use: answer_query
```

**The nesting matters, and getting it wrong is silent.** `profile.yml` is deliberately not parsed
with `deny_unknown_fields` (§2), so a `capability_ceiling` written at the top level — outside
`config:` — is dropped without a word: the profile compiles, `config` comes out empty, and nothing
is ever checked. A ceiling that silently does not apply is worse than no ceiling, so if you author
one, confirm it reached the IR's `config` block before relying on it.

Note this is the *profile's own* `config:`, not a mount entry's `config` (§3, mount table above) —
non-null values there are rejected because they were previously ignored. `capability_ceiling`
bounds what **any** component this profile mounts is allowed to declare in its own
`required_capabilities`, including the `llm:<tier>` entries compile derives from its steps: a mounted
component whose effective `required_capabilities` names a capability outside the declared ceiling
fails compile, naming both the component's requirement and the profile's declared set. Capabilities
only a dispatcher implies from a node's shape are not part of that list and are not checked here. See [§8](#8-guardrails-and-capabilities) for how this differs from
capability resolution.

`capability_ceiling` is optional. A profile that omits it compiles exactly as before this field
existed, with nothing to check and nothing recorded.

**What is NOT in a profile** (all runtime-injected, or a different layer): tier → concrete model
mapping, cloud/local choice, database connections, and which runtime/back-end you dispatch to.

### 3.1 Component source resolution: Local vs Hub

`use` doesn't say *where* an `id` resolves from — that's decided by `warble compile` against two
source kinds:

- **Local** — the profile's own `components/` dir, plus any `--component-dir <path>` (repeatable).
  This is how a profile author defines its own components, or a host mounts a product-specific
  library alongside the Hub.
- **Hub** — the shared, portable component library. An `id` with no matching Local source falls
  through to the Hub. In this checkout, that's `hub/components/` on disk; outside a checkout —
  a released `warble` binary with no `hub/` directory next to it — the Hub is resolved from a
  per-user cache, fetched over the network and checksum-verified against the CLI's own version (or
  `--hub-version <version>`) on first use. `--hub-dir <path>` overrides the root for the whole
  compile regardless of checkout, bypassing both the in-repo directory and the fetch/cache path.
  See [Mounting components](/guides/mounting-components#hub-resolution-outside-a-checkout) for the
  full resolution order and failure modes.

All Local sources outrank the Hub. Within the Local tier there is **no priority order**: two Local
sources defining the same `id` is an ambiguous configuration and a compile-time loud fail, never
"first one wins" or "last flag wins." An `id` missing from every Local source *and* the Hub is a
plain "unknown component id" compile error — resolution does not fall back any further than these
two tiers.

---

## 4. Context binding

`context.project` in the profile points indirectly at the bound context. The indirection file
(`context/binding.yml`) declares which kind of context it is and how to reach it:

```yaml
# examples/render-demo/context/binding.yml
kind: prepared
project: ../jaffle-wren
document: context/context.json
```

**A `prepared` binding is fine-grained:** `project:` is the bound layer's identity (the coarse
locator back-ends need and `{{project}}` renders), while `document:` names a projection the host
already resolved — metrics, dimensions, grains, a lineage DAG and an impact analysis. The compiler
evaluates every precondition against that, which is what unlocks the semantic `blast_radius`
guardrail (`capability-model` §7.1). A missing or malformed document fails loudly: the binding
named a file the host was supposed to write, so its absence is a broken pipeline rather than a layer
without semantics.

### 4.1 `kind` — which sort of context this is

Every binding **must** declare what kind of context it names. There is no default: no one kind is
the obvious meaning of silence, since `prepared` needs a `document:` and `external` reads nothing.

```yaml
kind: prepared
project: ../jaffle-wren
document: context/context.json
```

`kind` is an **open string**, opaque to the compiler — the same treatment `tier` gets in the IR and
`provider` gets in the models binding, and for the same reason: the set of context kinds belongs to
whoever hosts warble, not to warble. Three kinds are resolved natively:

| `kind` | what `project` names | loader |
| --- | --- | --- |
| `prepared` | the layer's identity — the **host**-resolved document is named by `document:` | `PreparedContext` |
| `raw_source` | a directory holding `schema.json` — the constitutive family's pre-semantic input | `RawSourceContext` |
| `external` | a locator for a layer held elsewhere — nothing is read | `ExternalContext` |

Declaring it replaces guessing. The kind used to be inferred from what the bound directory happened
to contain, so a `schema.json` directory bound as a semantic layer was silently accepted as a raw
source; now that is an error naming the kind to declare instead.

**`kind: wren_project` is retired.** Warble once read a wren project directly, which meant linking
that format's library — the thing this repo no longer does. The name is still recognized, purely so
an older binding gets told what to write instead of the generic unknown-kind error: have the host
read the project and write a prepared-context document, then bind it with `kind: prepared` and a
`document:`. Any other unknown kind needs a host-supplied `ContextResolver` (§4.2).

### 4.2 `external` — the layer is not here

```yaml
kind: external
project: remote-service://analytics     # a locator, never a path; warble reads nothing
```

For a profile that delegates its analysis, the semantic layer lives wherever the answers come from.
`external` says so: no I/O at compile, and a bound context that **answers no predicate at all**. Any
`context_precondition` over it is therefore *unanswerable* — the author is told to bind a context
that can answer, rather than having a gate silently evaluated against a layer nobody read.

Two consequences follow, and both are the point rather than side effects:

- **The IR omits `context_binding.resolved` entirely** (absent, not an empty block). Empty
  collections are indistinguishable from a genuinely empty project, so emitting them would state
  "this layer has no metrics" about something no one introspected.
- **Back-ends must not present that absence as knowledge.** The Claude Code target replaces its
  schema digest with an explicit "you know nothing about which models exist; never rule a question
  out on the strength of this absence" — because an empty digest reads to a model as an inventory.

The alternative — binding a convenient local project as a stand-in — is worse than binding nothing.
Nothing checks a stand-in against the layer that actually answers, and a digest describing the wrong
domain makes the agent confidently deny things that exist.

### 4.3 `prepared` — the host resolved it

```yaml
kind: prepared
project: jaffle-shop                    # the layer's identity, as for every other kind
document: ./target/warble-context.json  # what the host wrote before invoking warble
```

`project` keeps the meaning it has everywhere else — the bound layer's identity, echoed into the
IR and the `{{project}}` placeholder — and the document is a field of its own. Pointing `project`
at the file instead would put the filename into every prompt, telling the agent it works on a
project called `context.json`.

Reading a semantic format means depending on that format's libraries. `prepared` removes the
obligation: the host reads its own format however it likes and hands warble the narrow projection
the compiler actually probes — the Info collections and the lineage DAG, both Warble-owned shapes.
Everything downstream behaves identically to a natively-read context, because it is the *same*
`ContextLoader` trait behind it: `context_precondition` evaluation, `blast_radius`, and the IR's
`context_binding.resolved` summary all work unchanged.

This is the only route open to a host that drives `warble` as a **subprocess**. `ContextResolver`
is a Rust trait, so supplying one means linking warble as a library; a host shelling out to the
binary cannot. `prepared` moves the same seam onto the wire.

The document:

```json
{
  "context_version": 2,
  "parseable": true,
  "parse_error": null,
  "metrics": [{"name": "total_revenue", "owner": "revenue", "declared": true,
               "additivity": "additive"}],
  "dimensions": [{"name": "ordered_at", "owner": "orders", "is_temporal": true}],
  "models": [{"name": "orders", "has_timestamp": true, "columns": ["id", "ordered_at"]}],
  "lineage": {
    "nodes": [{"id": "model:orders", "kind": "model"},
              {"id": "metric:revenue.total_revenue", "kind": "metric"}],
    "edges": [{"from": "model:orders", "to": "metric:revenue.total_revenue"}]
  },
  "lineage_diagnostics": [],
  "source_introspectable": null,
  "raw_docs_readable": null,
  "analysis": {
    "impact": {
      "model:orders": {"downstream": ["metric:revenue.total_revenue"],
                       "severity": {"rank": 3, "name": "semantic"}},
      "metric:revenue.total_revenue": {"downstream": [],
                                       "severity": {"rank": 0, "name": "none"}}
    },
    "consumers": {"queries": 0, "dashboards": 0}
  }
}
```

**`analysis` is the host's reading of its own layer**, not warble's. Building a lineage graph is
one judgement; deciding that a silently shifted metric is worse than a broken model is another, and
the second is a statement about what those objects *mean* — which belongs to whoever owns the
semantic format. So the host supplies both the per-seed `impact` and the consumer totals, and
warble consumes them.

The field is named `impact` rather than after warble's own `blast_radius` query: what the host
computes is the question a person asks — *what breaks if I change this?* — and the answer stops
being warble's to derive.

`severity` travels as a **rank plus a name**. Warble orders by `rank` and never matches on `name`:
a label warble has never heard of is carried through untouched rather than rejected or normalized.
That is what lets a host use its own vocabulary without teaching warble anything.

Five rules make it hard to be quietly wrong:

- **`context_version` is not the IR version.** This contract runs between a host's adapter and
  `warble compile` and versions on its own schedule. A version this build does not read is a
  loud-fail, never a best-effort parse.
- **Unknown fields are rejected**, not ignored. A field warble does not understand means the
  producer is describing something warble would otherwise silently drop.
- **`time_dimensions` is derived**, not carried: it is the `is_temporal` subset of `dimensions`, so
  the two cannot disagree.
- **An absent `analysis` is not an empty one.** Omitting it says the host analysed nothing; an
  empty object says it looked and found nothing. Collapsing the two would invent a claim the
  producer never made.
- **Omission preserves unanswerability.** Leaving out `source_introspectable` keeps the predicate
  *unanswerable* rather than making it a confident `false` about a raw source nobody read — the
  same distinction `external` draws, at field granularity.

A missing or malformed document is an error, not an empty context: the binding named a file the
host was supposed to write, so its absence is a broken pipeline rather than a project without a
semantic layer.

**Producing one.** A host does not hand-roll the format. Anything implementing `ContextLoader` —
including an adapter living in a consuming repository — renders a correct document through
`prepared_document_from`, so the producing and consuming halves cannot drift apart. Warble's own
tests use exactly that path: they write the native adapter's projection and read it back, and
assert the resulting `context_binding.resolved` is identical to binding the project natively.

**Any other `kind` is a host's**, resolved through a `ContextResolver` the host passes to
`compile_project_to_ir_with` — the context-side counterpart of supplying your own component sources.
Fields the compiler does not know are preserved for that resolver, and `project` becomes whatever
locator it understands rather than a path:

```yaml
kind: remote_service
project: remote-service://analytics     # never interpreted here; echoed into the IR and {{project}}
project_id: 42               # a field only the host's resolver reads
```

This is how a profile binds a semantic layer that is not a directory at all — one held by a service
that will answer the questions itself, say.

**Compile stays offline.** `warble compile` must be runnable without network access or credentials,
so the seam never obliges a resolver to fetch anything. A host binding a remote layer resolves from a
snapshot it pulled earlier, or returns a loader that declines the schema probes via
`ContextLoader::can_answer`. Declining is a supported position, not a broken one: a declined
predicate is reported as *unanswerable* ("cannot be evaluated … Refusing rather than answering
wrongly"), never as an answerable `false`. A component that declares no schema preconditions
compiles against such a context unimpeded — which is what a profile that delegates its analysis
elsewhere should be doing anyway.

What such a binding does **not** buy on its own is drift detection: whether the bound layer still
matches what the service serves is the host resolver's question to answer.

---

## 5. Component types and realization kind

The `type` classifies the behavior. `realization_kind` says how it wires to the LLM. When a
component omits it, compile derives it from `type` by this table; an authored value, or a profile
mount's override, wins:

| `type` | derived `realization_kind` | why | v1 |
| --- | --- | --- | --- |
| `analytical` | `skill` | read-only query/render; the driver runs it in-loop | ✅ implemented |
| `assertive` | `tool` | monitoring: its own tier + an alerting boundary | ✅ implemented |
| `mutating` | `gated-tool` | edits: tool + a hard human-approval gate | ✅ implemented |
| `constitutive` | `gated-tool` | reads a raw source and proposes a scoped semantic-context mutation | ✅ implemented |
| `orchestrating` | `skill` | routes to sub-agents; callees are called as tools | ▫ scaffolded |

`constitutive` reuses the four-valued outcome union: it emits `kind: mutation` with
`target: context`, not a fifth outcome arm. It binds `kind: raw_source` input and uses
`source_introspectable` or `raw_docs_readable`; the shipped `RawSourceContext` adapter answers
those probes. `bootstrap_mdl` and `enrich_knowledge` are the reference components, with
`context_write_authz.scope` confining their proposed writes to `models/` and `knowledge/`.

`analytical`, `assertive`, `mutating`, and `constitutive` have shipped compiler and dispatcher
paths, though target support remains subject to each dispatcher's wall-hit matrix. `orchestrating`
remains a documented, loud-failing extension point.

---

## 6. Steps, tiers, and the render contract

### 6.1 Tiers (not model names)

A step declares a **tier** — an abstract capability class — not a concrete model:

- `strong` — the capable/expensive tier (v1 dispatches this to `opus` on the Claude Code target).
- `cheap` — the fast/cheap tier (v1 → `haiku`).

Tiers travel in the IR; the *dispatcher* binds tier → concrete model at dispatch time. This is what
lets the eval loop ablate `strong→opus` vs `strong→haiku` over the same profile.

Tiers are set — and re-set — at two authoring layers, with the mount override taking precedence:

**1. Component default** — each step names its tier (`component.yml`):

```yaml
llm_steps:
  - { name: plan_dashboard, tier: strong, prompt_ref: steps/plan_dashboard.md, produces: dashboard_plan }
  - { name: compose_layout, tier: cheap,  prompt_ref: steps/compose_layout.md,
      consumes: [dashboard_plan], produces: dashboard,
      component_calls: [{ alias: answer, component: answer_query }] }
```

**2. Profile per-step override** — a mount may retune a specific step's tier (`profile.yml`):

```yaml
components:
  - use: generate_dashboard
    tier_overrides:
      compose_layout: strong      # this instance runs compose_layout at `strong`, not the cheap default
```

The effective tier is the component-authored tier, optionally replaced by `tier_overrides` for that
step, then carried into the IR's `llm_calls[].tier`.

### 6.1.1 Defining tier → model (at dispatch)

Which **concrete model** each tier becomes is deliberately *not* in the profile — it is a
**dispatch-time binding**, so the same compiled IR can run against different models (that's exactly
the axis the eval loop ablates). Tier names are an **open vocabulary**: `strong`/`cheap` are the
standard core (use them to keep components portable), but you may define your own tiers at whatever
granularity you like. A step whose tier has no binding is a **loud-fail** at dispatch.

**A tier→model config file** (`--models-config`) — deployment-scoped, not committed with a profile:

```yaml
# models.yaml
tiers:                       # tier name → model alias; declaration order = priority (earliest = strongest)
  strong: claude-opus-4-8
  cheap:  claude-haiku-4-5
  local:  qwen2.5            # a custom tier — any name you like
  orchestrator: claude-sonnet-5   # reserved tier: the per-step-tier split's routing-loop model
```

`orchestrator` is a **reserved core tier**: it's a dispatch role (the driver of a per-step-tier
split), not something a component declares on a step. It lives in the same `tiers` map so the config
has a single concept — a tier is just a named model role. It's only required when a component
actually splits; if omitted then, dispatch fails loudly naming it.

```bash
warble dispatch ir.json --target claude-code:headless --out agent --models-config models.yaml
```

**Or the inline shortcut** for the three standard tiers (no file):

```bash
# defaults shown; override any of them
warble dispatch ir.json --out agent \
  --strong opus \
  --cheap  haiku \
  --orchestrator sonnet      # sets the reserved `orchestrator` tier (the split driver)
```

`--models-config` takes precedence when both are given. So a `strong` step emits
`model: <strong's model>`, a `cheap` step emits `model: <cheap's model>`, and — when a component's
steps span tiers and are realized as subagents — each subagent gets its tier's model while the
driver gets the `orchestrator` tier. If a component uses `tier: local` and the config doesn't define
`local` (or splits without an `orchestrator` tier), dispatch fails loudly naming the tier. The eval
runner varies this same binding per run (`strong→opus` vs `strong→haiku`) to produce its Pareto.

> **Granularity is target-dependent, and richer per-tier fields already exist today.** A tier value
> may be a structured `{ provider, endpoint?, model }` map, not just a bare model alias — see
> `binding-spec` for the full format, versioning, and the open-string `provider` contract. The
> Claude Code CLI target still only *consumes* the `model` field (connection/auth are owned by the
> Claude Code runtime, not the emitted files); the Agent SDK back-end, which drives the model
> directly, reads `provider`/`endpoint` too — that's what makes hybrid local+cloud dispatch possible.

### 6.2 Per-step tier + the I/O contract

A single `skill` component may have steps at **different** tiers (e.g. `plan=strong`,
`compose=cheap`). The author only declares each step's tier (the *intent*). Whether a divergent-tier
step must become an isolated call is a *runtime* detail:

- A runtime that can switch model in-loop just does so.
- The Claude Code CLI target can't (a static agent file has one `model`), so it realizes each
  divergent-tier step as a **subagent**, and the driver marshals state across the boundary using the
  step's named **`consumes` / `produces`** slots.

That is why steps carry `consumes`/`produces`: named slots only, no conditionals or loops (so the
composition layer never grows into a data-flow DSL). The component declares
`required_capabilities: [llm:per_step_tier]` — the generic requirement "every call runs at its
declared tier" — never a mechanism like "subagent".

### 6.2.1 Conditional steps and the `when` guard vocabulary

`llm_steps[].conditional: true` marks a step that only runs sometimes. Before v0.3 the bare boolean
was the whole contract — the WHEN-logic lived entirely in the step's own hook/prompt, invisible to
the compiler. v0.3 makes the *reason* a step is conditional visible (still without introducing a
data-flow DSL — invariant #3): a `conditional: true` step must also declare a `when` guard naming
**why** it's conditional, drawn from a closed 3-name vocabulary:

| `when.guard` | `when.target` | Meaning |
| --- | --- | --- |
| `on_failure` | an upstream step name | Runs only if that step failed |
| `on_flag` | a dotted `artifact.field` | Runs only if that boolean field on a produced artifact is true |
| `on_missing` | an artifact name | Runs only if that artifact was not produced |

```yaml
llm_steps:
  - { name: generate_sql, tier: strong, prompt_ref: steps/generate_sql.md,
      consumes: [query_intent], produces: query_result }
  - { name: repair_sql, tier: strong, prompt_ref: steps/repair_sql.md,
      consumes: [query_result], produces: repaired_result,
      when: { guard: on_failure, target: generate_sql } }   # `when` implies conditional: true
```

Compile enforces the full `(conditional, when)` matrix as a loud fail, never a guess:

- `conditional: true` with **no** `when` — refused. Bare `conditional: true` no longer implies a
  condition; the author must name one.
- `when` present and `conditional` omitted — the step is conditional; `conditional: true` beside it
  is redundant but valid.
- `when` present with `conditional: false` — refused. The two contradict each other.
- `when.guard` not in the vocabulary above, an empty `when.target`, or an `on_flag` target with no
  `.` (it must be a dotted `artifact.field`) — all refused.
- `conditional: false` (the default) with no `when` — the ordinary, unconditional case; valid.

The guard travels into the IR as `llm_calls[].when` (`{ guard, target }`, or `null` when the step
isn't conditional) — see [`ir-schema`](/reference/ir-schema). Like `context_precondition` (§2.1), this
is a closed vocabulary grown only when a real case demands it — no boolean algebra, no expressions,
no imperative logic.

### 6.2.2 Per-step capability boundary and exclusive artifacts

A component's `required_capabilities` (§8) is declared once, for the whole component. When its
steps are realized as separate calls (§6.2), every step gets that whole set by default — the finest
boundary available is "everything this component can do". `llm_steps[].capabilities` narrows that
per step:

```yaml
llm_steps:
  - name: plan_query
    tier: strong
    prompt_ref: steps/plan_query.md
    produces: query_plan
    capabilities: [render_contract]        # this step only needs to shape the output, not run SQL
  - name: run_query
    tier: cheap
    prompt_ref: steps/run_query.md
    consumes: [query_plan]
    produces: query_result
    capabilities: [sql_execution:read_only]
```

`capabilities` must be an exact-string subset of the component's `required_capabilities` — no
inference, no hierarchy. A step naming one outside that set is a compile-time loud fail identifying
both the step and the offending capability. A step that omits `capabilities` entirely keeps today's
behavior unchanged: it is treated as needing the component's full `required_capabilities` set. This
is a compile-time narrowing of *what a step is declared to need*, not a runtime identity or actor
concept — a target that realizes divergent-tier steps as separate calls (§6.2) already gives each
one its own call boundary; `capabilities` just tells that boundary what to hand it.

`llm_steps[].produces_exclusive: true` marks a step's `produces` artifact as one only that step may
write. It is a provenance marker on the artifact, kept as a separate boolean rather than folding it
into `produces` itself, and it says nothing about *who* enforces that — same as above, enforcement
is whatever already scopes a step's own call.

Both fields are additive: a step authored before either existed, or one that never sets them,
compiles to exactly the IR it did before — see `llm_calls[].capabilities` / `llm_calls[].produces_exclusive`
in [`ir-schema`](/reference/ir-schema).

### 6.2.3 Same-profile component calls

`llm_steps[].component_calls` is a step-local allowlist of `{ alias, component }`
entries. The structured field authorizes which mounted component the step may invoke; the rendered
`prompt_ref` tells the model when, how often, and with what request to use the alias. A component id
written only in prompt prose grants no authority.

This is deliberately separate from `consumes`/`produces`, which remain artifact flow between steps
of one component invocation. Call edges add no loop, branch, ordering, or scheduling language. The
first slice requires unique `components[].use` mounts, validates the post-overlay graph as a DAG,
and gives every callee its own capabilities, guardrails, context, models, and fresh runtime call. A
non-empty allowlist implies the required runtime-provided `component_invocation` capability on the
component and declaring step; a profile capability ceiling must include that implied authority.

See [`component-composition`](/reference/component-composition) for the full identity, entry,
request/result, closure, authority, budget, cancellation, target-support, and IR-migration
contract. The compiler emits the authorization in IR v0.9; executable targets wall-hit until they
can enforce the runtime half of that contract.

### 6.3 Render contract (`effect.render_blocks`)

`render_blocks` is a list of **typed blocks** the component emits — each a block type plus its field
schema (Warble ships a small stdlib: `kpi_card`, `table`, `chart`; components may extend it):

```yaml
effect:
  render_blocks:
    - type: kpi_card
      fields: { label: string, value: number, unit: "string?" }
    - type: table
      fields: { columns: "string[]", rows: "row[]" }
    - type: chart
      fields: { chart_type: string, x: string, series: "string[]", rows: "row[]" }
```

(Shorthand: a bare `render_blocks: [chart, table, kpi_card]` normalizes to typed entries with empty
field schemas.) The IR declares *types + data contract*; **how** a block becomes pixels is the
renderer's job. Two flavors at dispatch (`--render-flavor`):

- **programmatic** (default) — the agent stays fully read-only and emits a `{ blocks, summary }`
  JSON envelope; `warble render` turns it into a self-contained `dashboard.html` deterministically.
- **prompt** — the agent writes the HTML itself (needs the `artifact_write` guardrail).

---

## 7. Triggers

`trigger.kind` says what starts the component:

| kind | meaning | v1 |
| --- | --- | --- |
| `one_shot` | run once on request (a single headless invocation) | ✅ |
| `scheduled` | run on a cadence (borrows a scheduler) | ✅ |
| `event` | run on a pub/sub event (borrows an event bus) | ▫ scaffolded (loud-fail) |

---

## 8. Guardrails and capabilities

### Guardrails — the safety floor

Guardrails are declared constraints. Each is either:

- **`locked: true`** — a safety floor a profile **cannot** remove or weaken (e.g.
  `read_only_execution` on read-only components; `human_approval` / `must_dry_run` on mutating ones).
  A profile that tries to weaken a locked guardrail is a **compile-time loud-fail**.
- **`overridable: true`** — normalizes to `locked: false` in the resolved IR. A profile may patch
  only the resulting `locked` value, using a map-shaped mount patch such as
  `guardrails: { verbosity: { locked: true } }`; it cannot tune threshold, cadence, alert routing,
  or other guardrail data. Agreeing values on both `locked` and `overridable` are fine; conflicting
  values are a compile-time loud-fail.

A guardrail that declares neither — a bare name such as `- read_only_execution`, or a mapping such
as `{ name: artifact_write, scope: "." }` — is **locked**: leaving a guardrail open has to be written
down. The `guardrails` key itself is required, even when the list is empty, and compile never infers
a guardrail from `type` or anything else.

Two guardrails are kept on **separate axes** because writing a dashboard file is not the same as
mutating the warehouse:

- `read_only_execution` — never mutate data (enforced via the tool allowlist + wren `strict_mode`).
- `artifact_write` (scoped) — may write only the output dir (the HTML). Needed only on the
  prompt render flavor; the programmatic flavor keeps the agent entirely read-only.
- `attestation_gate` — a terminal action may proceed only on a **fresh, passing attestation**
  produced by an earlier step. Its `threshold` names `attested_step` and `terminal_action` (the two
  a checker correlates), plus `attested_by` and the bounded-retry escape `max_attempts` /
  `on_exhaustion`. **It is checked offline by the compliance scorer, not enforced at runtime by any
  target**, and `attested_by` is not checked at all — a trace records tool calls, never actors. Read
  [`enforcement-seam`](/reference/enforcement-seam#7-attestation_gate--declared-scored-offline-not-yet-enforced)
  before relying on it. Reference project: `examples/attestation-demo`.

A guardrail's `name` is an **open string** — the compiler has no name vocabulary, unlike
`context_precondition` predicates and `when.guard` names, which are closed and loud-fail. `scope`
and `threshold` are passthrough (see [`ir-schema`](/reference/ir-schema)), so a new guardrail's
structured policy needs no schema change. What it does need is a consumer: an unrecognized name
reaches every back-end's guardrail table and falls through to that table's default. Declaring one
buys you the declaration and whatever the manifests render from it — never enforcement you did not
write.

### Capabilities — what the component needs of its runtime

`required_capabilities` lists what the component needs (e.g. `sql_execution:read_only`,
`render_contract`, `llm:per_step_tier`, `scheduler`). Compile appends the `llm:<tier>` of each step
tier the component uses, so those need not be listed; everything else is declared. At dispatch, each
is resolved against the
target's profile as **native / realize-via / degrade / fail**; safety-critical capabilities never
silently degrade, and an unmet required capability aborts with a clear error. See
[`capability-model`](/reference/capability-model).

#### `capability_ceiling` — authorization at compile time, not resolution at dispatch

A profile's `capability_ceiling` (§3) and a component's `required_capabilities` (above) sound like
two ends of the same idea, but they are checked at different times, for different questions, and
neither substitutes for the other:

| | `capability_ceiling` | `required_capabilities` |
| --- | --- | --- |
| Question | May a component of this profile require this capability at all? | Can the target this IR is dispatched to actually honor it? |
| Checked | Compile time, once, regardless of target | Dispatch time, against the specific target's profile |
| Outcome | Pass, or a compile-time loud-fail | native / realize-via / degrade / fail |
| Declared on | The profile | The component |
| Scope | Every component the profile mounts | One component's own needs |

A component's requirement has to pass the ceiling before it is ever handed to dispatch-time
resolution — a capability outside the declared ceiling fails compile and never reaches a target at
all. Passing the ceiling proves nothing about resolution: a capability inside the ceiling can still
degrade or fail against a target that does not support it. The two checks are independent gates in
series, not one check wearing two names.

Containment is exact string-set matching, not a hierarchy: a ceiling of `sql_execution` does not
admit a component requiring the narrower `sql_execution:read_only` — the `:` qualifier is not an
ordering, and a profile that means to allow both must list both. See
[`ir-schema`](/reference/ir-schema#capability_ceiling-additive-since-v07) for the exact error and the
`config` block shape.

#### `context_isolation` — keep the working-out out of the caller's context

A component doing multi-step work leaves that work where it runs: the tool calls, the intermediate
queries, the repairs. In a conversation the user is reading, that is noise between them and their
answer. `context_isolation` declares that it must not land there.

The claude-code targets realize it by running the **whole component in one child agent**, so the
caller sees a single delegation and a single result. Note the granularity: the `llm:per_step_tier`
split *also* uses child agents, but one per step, which means the parent marshals every artifact
between them and each one passes through the context being protected. Isolation is the coarser
boundary, and it is the one that works for this.

The two therefore conflict, and isolation wins: a component declaring both runs all its steps in one
child at one model (the strongest tier declared). That is a real loss of per-step tiering, so it is
recorded — the child's markdown carries the tier-collapse comment and `capability-report.json` gets
an `isolation` block naming the model the steps collapsed onto.

Isolation is a property of the *process*, not of the answer. A component that also wants its
derivation kept out of the answer text should say so in its `effect.render_blocks` — a `definition`
block demotes the method to its own field rather than deleting it, which keeps the answer readable
without making it unauditable.

---

## 9. How it all resolves

```
IR node = resolved( component  ⊕  supported mount fields  ⊕  context )
```

`warble compile <project> -o ir.json` merges the three layers and runs the loud-fail checks:

- `bind: required` not supplied by the profile → **fail**.
- a profile tries to weaken a `locked` guardrail → **fail**.
- context precondition not met (an unparseable or missing bound context) → **fail**.

The resolved IR is then consumed by any back-end (`warble dispatch`). Try it:

```bash
warble compile examples/render-demo -o /tmp/ir.json
warble dispatch /tmp/ir.json --target claude-code:headless --out /tmp/agent
warble manifest /tmp/ir.json        # the capability manifest projected from the IR
```

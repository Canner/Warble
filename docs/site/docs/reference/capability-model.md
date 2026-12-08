---
title: "Capability model"
description: "How dispatch resolves each IR-declared capability against a target runtime's capability profile — native, realize-via, degrade, or fail."
---

<!-- @generated from docs/spec/capability-model.md by scripts/gen-reference.mjs — do not edit; edit the spec and re-run `npm run gen:reference` -->

> The unifying mechanism behind every "wall-hit". Dispatch is not just IR→files translation; it is
> a **capability linker**: it resolves each capability the IR requires against the target runtime's
> **capability profile**, and for each one chooses native / realize-via / degrade / fail. This is
> the LLVM "target-feature legalization" step applied to data-agent behavior.
> Status: implemented — the resolution algorithm in §4 runs today as part of `warble dispatch`, not
> just an agreed direction. Subsumes the per-feature designs for per-step tier and render contract,
> and the open wall-hits #3 (semantic guardrails) and #5 (triggers). The
> `component_invocation` entry in §7.3 is executable on `claude-agent-sdk:local` and on Codex local
> composed `orchestrate` with explicit component bindings and its documented eligibility limits.
> Other shipped targets keep an explicit fail wall.

---

## 1. A runtime target is `engine × mode × host-surface`

The unit dispatch links against is **not** "Claude Code" but a specific target with a concrete
capability set. The same engine in different modes is a **different target**, because capabilities
differ — and not monotonically ("better/worse"), but as genuinely different sets.

| capability | CLI interactive (TUI) | CLI headless `-p` | VS Code / web host |
| --- | --- | --- | --- |
| `human_approval` | ✅ native (prompt / plan-mode) | ❌ no human → **fail** or external channel | ✅ |
| `render_contract` (chart/kpi) | ⚠️ degrade (terminal markdown) | ⚠️ realize-via (html file) / degrade | ✅ native (components) |
| `structured_output_capture` (trace, programmatic render) | ❌ not captured | ✅ native (stream-json) | ✅ |
| `subagent_dispatch` (per-step tier) | ✅ | ✅ | ✅ |
| `scheduler` / `event_bus` (triggers) | ❌ | ❌ | ❌ (all need external) |

Note headless *loses* `human_approval` but *gains* `structured_output_capture` — that is exactly
why they must be two targets, not two flags on one.

`codex:local` is a **model-level peer target**, not a new value in the IR and not an alias for a
Claude target. Its dispatcher reads the same target-neutral IR directly and legalizes it onto an
explicit caller-selected transport: `exec` (fresh process per step), `turn` (persistent single-tier
thread), or `orchestrate` (independently tiered child agents). Each declared capability and guardrail
must resolve against target rules. Domain capabilities realize through caller-bound per-step MCP
tools (`--step-tool`); unsupported requirements fail instead of silently weakening the contract.
Shell, file mutation, web, browser, apps, plugins, skills, and delegation are disabled. The runtime
also rejects non-allowlisted, unfinished, or required-tool-free successful MCP traces and never emits raw MCP
arguments/results.

The persistent app-server path additionally legalizes the canonical analytical Ask shape:
`resolve_intent` runs on the cheap tier, `generate_sql` and conditional `repair_sql` run on the
strong tier, and each step is a named custom agent with its own exact Wren MCP allowlist. The
dispatcher verifies child role/model attribution, ordered `produces` to `consumes` transfer, and a
single `on_failure(generate_sql)` repair attempt. This is target/runtime parity only; it does not
enable Codex routing in the GenBI UI.

The same path also legalizes an **uncomposed** two-step dashboard shape: `plan_dashboard` runs as a
strong named agent, then `compose_layout` runs as a cheap named agent with exact read-only query
access. It validates the terminal envelope against the IR-declared render
contract and exposes a stable consumer-persistable render-artifact reference without granting file
mutation to either step. The canonical Hub `generate_dashboard` is now deliberately different: its
compose step carries an `answer -> answer_query` edge, so the dashboard caller has no query command
surface and the independently prepared callee owns read-only SQL. Codex local realizes eligible
component calls through explicit composed `orchestrate` bindings (§7.3). The canonical dashboard
requires a prepared-context snapshot for its `answer_query` callee; `warble check-context` evaluates
its retained precondition before model execution. No edge or precondition is dropped.
`render_contract` retains its best-effort criticality for supported uncomposed
dashboards: an invalid render envelope emits an explicit degradation and no artifact reference,
while step, tool, model, ordering, or data-execution failures loud-fail. The persistent path also supports the closed read-only
enrichment shape (pinned context, one tier, semantic-introspection/raw-material MCP capabilities);
host-owned `apply_enrichment` deliberately wall-hits before a model session starts. Every IR shape
outside the locked Setup, Ask, dashboard, and read-only enrichment contracts remains a loud wall-hit.

## 2. Four resolution outcomes per capability

At dispatch, every capability the node carries in `required_capabilities` — what the author
declared, plus the `llm:<tier>` of each step tier, which compile derives — and the capabilities the
resolver itself derives from render/effect shape, trigger, divergent `llm_calls[].tier`, and mutation
outcome, resolves to exactly one of:

| outcome | meaning | example |
| --- | --- | --- |
| **native** | target provides it directly | interactive `human_approval` |
| **realize-via** | no native, but mappable onto a borrowed equivalent | `per_step_tier` → subagents; `render_contract` → html renderer; `scheduled` → external cron |
| **degrade(warn)** | no faithful support; an acceptable lossy fallback exists — **must be logged** | `render_contract` → markdown |
| **fail** | no support, no acceptable degrade, and the requirement is load-bearing | headless `human_approval`; `blast_radius` under coarse binding |

Historical note: v0.1's per-step-tier "collapse to one model" was a **silent degrade**; v0.2 turned
it into **realize-via** (subagents). The four outcomes were always there — this model names them.

## 3. Criticality decides fail-vs-degrade

Each target capability-profile entry carries a **criticality**, generalizing the
`guardrails.locked/overridable` distinction to capabilities:

- **safety-critical** (maps to `locked` guardrails: `human_approval`, `write_authz`, `blast_radius`)
  → if unsupported, **must fail — never silently degrade**.
- **best-effort / presentational** (e.g. `render_contract`) → degrade + warn is acceptable.
- `required` and `best-effort` entries may resolve as the target declares. There is no shipped
  profile-authoring surface that changes a capability's criticality or its fail/degrade outcome;
  those are target/provider-profile data. Safety-critical entries may never degrade silently.

## 4. Resolution algorithm + report

```
for each required capability C in the resolved IR:
    p = target_profile.lookup(C)
    outcome[C] = native | realize-via | degrade | fail   (per §2, gated by C.criticality per §3)
if any outcome == fail (load-bearing):
    abort dispatch with a loud error naming C and the target
else:
    emit the realized agent + a capability-resolution report
```

The dispatch output is therefore **either** a loud failure naming the unsupported load-bearing
capability + target, **or** the realized agent **plus a resolution report** listing every
capability and its outcome. **Degradation is never silent** — it always appears in the report
(the "no silent caps" rule).

## 5. Why this is the core mechanism

- It **subsumes every wall-hit**: #1 per-step tier, #2 render, #3 guardrails, #5 triggers are each
  just "capability C's resolution on target T." Patching them individually was the symptom; this is
  the mechanism.
- It makes **portability checkable before running** (the Hub premise): a profile advertises its
  `required_capabilities`; any target can be scored **full / degraded / incompatible** ahead of
  time. The `engine × mode` granularity makes that answer precise (same profile: full on VS Code,
  degraded on headless CLI, fail on a no-FS sandbox).
- It keeps the front/back-end split honest: the **IR names required capabilities only**, never
  mechanisms (`html`, `subagent`, `cron` never appear in the IR). Legalization to a target's
  mechanisms and assignment of `criticality`/`provided_by` are the target profile's job.

## 6. `provided_by` — who supplies the capability

A capability's resolution has a second axis besides the outcome: **who provides it**. This is what
separates borrowed table-stakes from the moat.

| `provided_by` | meaning | examples |
| --- | --- | --- |
| `runtime` (borrow) | the target (or a borrowed external) supplies it | `subagent_dispatch`, `component_invocation`, `scheduler`, `event_bus`, `human_approval`, `write_authz`, `render:html` |
| `warble` (built-in policy) | **only Warble can declare and enforce it** — a gate authored beside the behaviour it constrains | `blast_radius` (see §7.1) |
| `none` | nobody supplies it here → degrade or fail | — |

A capability entry may also declare `requires:` (a precondition on the *binding*, not the runtime),
e.g. `blast_radius requires: fine_grained_binding` → under coarse binding it loud-fails regardless of
runtime. **What satisfies that precondition is now the bound layer, not an adapter here:** a
prepared-context document that carries metric/grain-level resolution, a lineage DAG and an impact
analysis gives fine-grained binding, so `blast_radius` is gateable against any layer whose owner
supplies one. The `requires: fine_grained_binding` loud-fail fires for a target that binds
*coarsely*, and separately the gate itself fails loudly when a fine-grained binding carries no
analysis. This makes visible, in one place, which capabilities are **borrowed** (don't build) vs the
**one you must build** (`blast_radius`) — borrow every table-stakes capability the runtime already
provides; build only the one that declaration and enforcement make possible.

## 7. How the wall-hits map in

| wall-hit | capability | provided_by | typical resolution by target |
| --- | --- | --- | --- |
| #1 per-step tier | `llm:per_step_tier` | runtime | native (programmatic per-call model) · realize-via (subagents, CLI) · degrade→one model (warn) |
| #1b per-step **provider** (hybrid) | `llm:per_step_provider` | **warble** (executor/tool) · runtime (model runtimes) | realize-via (SDK: staged-executor / in-process-mcp · file target: bash-script / mcp-server) — see §7.2 |
| #2 render | `render_contract` | runtime | native (UI host) · realize-via (html renderer) · degrade→markdown (warn) · fail (no surface) |
| #3 guardrail (mechanical) | `human_approval`, `write_authz` | runtime (borrow) | native (interactive) · realize-via (approval channel) · **fail** (headless, safety-critical) |
| #3 guardrail (semantic) | `blast_radius` | **warble** | native (Warble policy over MDL lineage) · **fail** under coarse binding (`requires: fine_grained_binding`) |
| #5 triggers | `scheduler`, `event_bus` | runtime (borrow external) | realize-via (cron / pub-sub) · fail (no mechanism). Wiring (`emits`↔`trigger`) is Warble-derived; transport borrowed. |
| same-profile component call | `component_invocation` | runtime | Agent SDK: fresh isolated child invocation · Codex local composed orchestrate: trusted-step dynamic aliases and ephemeral children · other targets: **fail**; never degrade or inline |

### 7.1 `blast_radius` — the one capability Warble must build

> As-built implementation (types, graph construction, the read-only query, worked example, and
> current limitations): [`blast-radius`](/reference/blast-radius). This section is the design/rationale.

`blast_radius` = the downstream impact set of a **mutating** action, computed over the semantic
lineage DAG (`raw → models → relationships → metrics → views → dashboards/queries`). Changing a node
→ its transitive downstream closure is the blast radius. Impact severities:
- **structural** — a column dropped/renamed breaks downstream queries (loud);
- **semantic** — a metric definition change silently shifts the numbers for every consumer (dangerous);
- **compatibility** — type/grain mismatch.

Used as a guardrail, it is computed at **dry-run** (read-only analysis) and gates the **apply**
(write): `blast_radius_limit` → block or escalate to `human_approval` when the radius exceeds a
threshold or touches a protected/certified asset; empty radius (e.g. editing a description) →
auto-allow. Analysis (read) gates action (write); `trigger ⊥ guardrail` (auto-trigger ≠ auto-apply).

**Why it is `provided_by: warble` — and what changed about that answer.** The original argument was
that `blast_radius = f(semantic lineage)`, computable only by something that reads the semantic
graph, and that Warble was that something. Warble no longer reads any semantic format: the layer's
owner computes the impact set and supplies it, per
[decision on lineage ownership](/reference/blast-radius#1-ownership-split). So that argument now justifies
the *host*, not Warble, and cannot be what keeps this capability `provided_by: warble`.

It is worth stating the objection plainly rather than re-phrasing around it: if Warble only compares
a number it does not interpret, a generic runtime could compare two integers too, and calling that a
capability looks like inflation.

The answer is that the comparison was never the scarce part. What a generic runtime cannot do is
give the threshold **a place to be declared next to the behaviour it constrains**, and then refuse
the apply when the analysis is missing. Concretely, Warble supplies:

- a `blast_radius_limit` guardrail authored in the profile, compiled into the IR, and enforced at
  dispatch — not a check someone remembers to run;
- a decision (`allow` / `escalate` / `block`) derived from a declared policy rather than from
  whatever the agent decides to do about what it read;
- a **loud failure when the bound layer supplied no analysis at all**. Allowing an apply on the
  strength of an answer nobody gave is precisely the false negative a gate exists to prevent, so
  "no analysis" is an error, never an empty radius.

That is a property of the compile-and-dispatch contract, not of arithmetic, and it is the sense in
which `blast_radius` remains built rather than borrowed. The honest restatement: what moved out was
the *data-native* half (reading the graph); what stayed is the *behaviour-native* half (declaring and
enforcing the gate). Severity ordering travels as a **rank** on the layer's own scale, because what
makes one impact worse than another is a judgement about the layer's objects — see
[`blast-radius`](/reference/blast-radius).

### 7.2 `llm:per_step_provider` — hybrid (cloud + local in one run)

**What it is:** different steps of one component run on different *providers* within a single dispatch
— e.g. the `cheap` step on a local open-source model (ollama) and the `strong` step on cloud Claude.
This is **distinct from `llm:per_step_tier`**: that is same-provider *model* selection (which Claude
model per step), and a target can realize it while still being unable to do hybrid. The Agent SDK is the
proof — `agents[].model` varies the Claude model per step (`per_step_tier` = native) but **loud-fails on
a non-Claude model id**, so it does not by itself grant `per_step_provider`. The two must be separate
capabilities or "supports hybrid?" is mis-reported.

**Triggered by the binding, not the IR (so it is checked at dispatch, not resolve).** The IR carries
only tiers; whether hybrid is needed depends on the layer-3 `--models-config` binding (a step bound to a
non-Anthropic `provider`). So `per_step_provider` is **not** an IR-static `required_capability` and is
not in `impliedCapabilities`. Instead each back-end applies a **binding-time gate**: once the models
config is resolved, if any step's provider is non-native for the target, the target's profile MUST
realize `llm:per_step_provider`, else loud-fail (naming the step, provider, and target). All-cloud
bindings — including the shorthand string form `cheap: <model>`, whose provider defaults to `anthropic`
and which may name-route through a proxy — never trip the gate.

**How each target declares support** (this *is* the "does this dispatcher support hybrid?" answer —
read it in the target's capability profile, or on a loud-fail):

| target | outcome | via |
| --- | --- | --- |
| `claude-agent-sdk:local` | realize-via | `staged-executor` (Warble drives the steps) or `in-process-mcp` (an orchestrator `query()` calls a `dispatch_step` tool), selected by `WARBLE_HYBRID_MODE` |
| `claude-code:headless` / `:interactive` (file target) | realize-via | Two, chosen with `--hybrid-realization`: `bash-script` (default) — dispatch emits a local-inference script (`scripts/<step>.sh` → `local_infer.py`, OpenAI-compat) the driver runs via Bash for the LOCAL step; and `mcp-server` — dispatch emits a `.mcp.json` registering `warble mcp-serve` (a stdio MCP server), so the LOCAL step is the `local_infer` MCP tool. Cloud steps stay the driver's own `wren` work at its (strong) tier either way |

**File-target scope contract:** hybrid provider routing changes the realization, not the identity of
the emitted directory. Both file-target realizations therefore emit the same three profile-level
artifacts as all-cloud dispatch: one human-facing `RUN.md`, one model-facing `.claude/CLAUDE.md`, and
one merged session envelope at `.claude/settings.json`. The run document and scope prompt disclose
every LOCAL step's provider/model/endpoint, every CLOUD step's provider/model, and the selected
realization's artifacts (`scripts/local_infer.py` plus per-step wrappers/prompts, or `.mcp.json` plus
`mcp-steps.json`). Without those artifacts a caller can see component agents but cannot tell what
scope it entered, how local execution is bound, or how to run it.

The hybrid wrappers and MCP config intentionally contain canonical absolute paths because the
runtime must execute the emitted script or open the exact steps file. Those position-dependent
values are not suitable for the repository's byte-for-byte dispatch snapshot. Instead, deterministic
tests pin each realization's complete relative artifact set and the schema/content around the
absolute value (provider binding, local/cloud step disclosure, executable/config role).

All four realizations (SDK: staged / in-process-mcp; file target: bash-script / mcp-server) are
live-proven on `answer_query` (local `resolve_intent` on ollama qwen2.5 + cloud `generate_sql` on Opus,
correct result). The `bash-script` path carries a **guardrail trade-off**: the driver must be allowed to
run `bash` (to invoke the local-inference wrapper), a wider trusted-command surface than the all-cloud
read-only agent. The `mcp-server`/`in-process-mcp` realizations avoid this — the local call is an MCP
tool, gated separately from the Bash allowlist — which is why an MCP realization is preferred where the
read-only boundary matters.

**`provided_by`:** split — Warble supplies the *executor/tool* (the per-step sequencing + provider
routing + `produces`→`consumes` marshaling), while the *model runtimes* (the Claude SDK loop, the local
ollama endpoint) and the tool/MCP mechanism are **borrowed**. So Warble's own code is a thin router, not
an inference or orchestration engine — and if a runtime ever spans providers per-step natively, this
realization should retire in favor of borrowing it: own the callee + interface, not the caller's
loop.

### 7.3 `component_invocation` — same-profile calls

A non-empty step-level `component_calls` allowlist implies `component_invocation`. The capability
is target-neutral, `provided_by: runtime`, and `required`: a target may realize it only when it can
bind each alias to a statically prepared callee under a trusted active-step identity, run the child
with independently resolved authority, and return the normalized result without child-owned
persistence. There is no acceptable degrade. In particular, prompt inlining, silently dropping an
edge, or granting the caller the callee's tools is not a realization.

Capability resolution is necessary but not sufficient. A target also proves **effective authority
isolation**: two capability names mapped onto the same unrestricted command surface are the same
authority in practice. Removing `sql_execution:read_only` from a caller does not make it unable to
query if another granted capability still reaches the same SQL-capable surface. A target unable to
project a genuinely non-SQL caller surface must wall-hit.

The Agent SDK target declares this capability `native` through its dispatcher-owned isolated-child
handler. It exposes only the active step's aliases as ephemeral in-process tools, starts every
callee from its own immutable prepared record with session persistence disabled, and keeps one
root ledger and aggregate trace. Its first slice requires an Agent SDK-bound calling step and the
read-only callee shape in the composition contract; other provider or callee shapes wall-hit in
preflight. Codex local resolves it `realize-via` host-scoped dynamic aliases only with composed
orchestrate preflight, independent component bindings, and the Codex-specific call/step/deadline
limits documented in §10.2 of the composition contract. Reachable context preconditions are
reevaluated by the core verifier against the exact prepared context used in component prompts;
IR pass flags alone grant no authority. Its other transports and missing-binding paths still wall-hit. Other current targets declare the capability explicitly as `fail`, rather than
relying on an unknown-capability fallback. The full
authoring, closure, enforcement, budget, conformance, and activation contract is
[`component-composition`](/reference/component-composition).

## 8. To land later (implementation)

- **External declarative target capability profile format.** Today the engine×mode entries,
  including `criticality` and `provided_by`, are typed tables in each back-end; provider fragments
  can add bounded domain entries at dispatch.
- ~~Resolution pass in `warble dispatch` producing the report + loud-fail~~ — **landed**: `--target`
  selects the profile (e.g. `claude-code:headless`, `claude-code:interactive`) and dispatch runs this
  resolution today.
- Rewrite the remaining per-feature back-end notes as "capability C resolved on target T" rather than
  bespoke logic.

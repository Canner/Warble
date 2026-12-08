---
title: Writing a component
description: "Author a component.yml from its identity spine through llm_steps, guardrails, required_capabilities, and effect, plus the prompt files it points at."
---

A component is a directory: a declarative `component.yml` manifest plus one prompt file per LLM
step. It declares a reusable behavior — never a concrete dataset — so the same component can be
mounted by any profile whose bound context satisfies its preconditions. This guide walks through
authoring one field group at a time. For the type/realization_kind mental model, see
[Components](/concepts/components); for the exhaustive field list, see the
[profile schema reference](/reference/profile-schema).

**1. Lay out the directory**

```
components/answer_query/
├── component.yml
└── steps/
    ├── resolve_intent.md
    └── generate_sql.md
```

`component.yml` is pure data. The current manifest schema has no field that points at sibling hook
code; a hook-related manifest field is rejected as unknown. Keep this authoring directory to the
manifest and its prompt files unless a future schema explicitly adds a supported hook surface.

**2. Declare the identity spine**

```yaml
id: answer_query
# type: analytical                   (default) analytical | assertive | mutating | constitutive | orchestrating
# realization_kind: skill            (derived from type) skill | tool | gated-tool
# binding_mode: runtime_selected     (default) runtime_selected | pinned
```

`id` is the component's only identity: profiles mount it with `use:` and targets expose it as
the action name (the IR's `verb` key is derived from it). Older components may still carry a
`verb:` line; it is accepted only when it equals `id` and is otherwise a compile error, so leave it
out.

Only `id` is required here. `type` defaults to `analytical`, and `realization_kind` is derived
from `type` when you leave it out: `analytical` and `orchestrating` become `skill` (in-loop
instructions), `assertive` becomes `tool`, and `mutating`/`constitutive` become `gated-tool`. Write
`realization_kind` only to depart from that pairing; a mounting profile may still replace it.
`binding_mode` defaults to `runtime_selected`. The full list of defaults is in
[Defaults and derived values](/reference/profile-schema#defaults-and-derived-values). `analytical`, `assertive`,
`mutating`, and `constitutive` have shipped compiler and dispatcher paths; `orchestrating` remains a documented, loud-failing extension
point — dispatching it is a clean wall-hit, never a wrong agent.
See
[Components](/concepts/components) for what changes (and what doesn't) across the five families.

**3. Declare context requirements**

```yaml
context_requirements:
  - "a wren project (semantic layer) to query"
context_precondition:
  - { predicate: mdl_parseable }
```

`context_requirements` is free-text prose for discoverability — not compile-checked.
`context_precondition` is structured and machine-checked: each `predicate` must be a member of a
closed eleven-name vocabulary — `mdl_parseable`, `has_metric`, `has_queryable_dimension`,
`has_time_dimension`, `has_groupable_dimension`, `metric_additive`, `model_has_timestamp`,
`lineage_resolvable`, `wren_project_exists`, `source_introspectable`, and `raw_docs_readable` —
and `warble compile` evaluates it against whatever context the mounting profile binds. See
[Binding a context](/guides/binding-context) for how that evaluation works.

**4. Declare params**

```yaml
params:
  - { name: topic_default, bind: optional, default: "overview" }
  - { name: connection,     source: runtime-injected }
```

Each entry declares exactly one of `bind` (profile-supplied — `required` or `optional` with a
`default`) or `source: runtime-injected` (supplied by the runtime at dispatch/run time, never
committed to git). Declaring both, or neither, is a compile error.

**5. Write llm_steps and their prompts**

```yaml
llm_steps:
  - { name: resolve_intent, tier: cheap, prompt_ref: steps/resolve_intent.md,
      produces: query_intent }
  - { name: generate_sql, tier: strong, prompt_ref: steps/generate_sql.md,
      consumes: [query_intent], produces: query_result }
```

Each step names a `tier` (`strong`/`cheap` are the standard core; the vocabulary is open) — an
abstract capability class, never a concrete model — plus a `prompt_ref` pointing at a markdown file
under `steps/`, and named `consumes`/`produces` I/O slots. A step can also carry a `when` guard
(`on_failure`, `on_flag`, or `on_missing`) naming why it only sometimes runs; `when` makes the step
conditional, so `conditional: true` beside it is optional. `conditional: true` without `when`, or
`conditional: false` with one, is a compile error.

**6. Declare guardrails**

```yaml
guardrails:
  - read_only_execution                     # a bare name: locked
  - { name: verbosity, overridable: true }
```

The `guardrails` key is required, even as an empty list: it is the component's explicit safety
statement, and Warble never infers a guardrail from `type`. A guardrail is locked unless it says
otherwise — a bare name, or a mapping with neither `locked` nor `overridable`, is a safety floor no
mounting profile can weaken. `overridable: true` (or `locked: false`) normalizes to `locked: false`
in the IR; declaring both with conflicting values is a compile error. A profile
mount may patch only that `locked` value for a guardrail that is not already locked. It cannot tune
a threshold, cadence, routing target, or other guardrail data.

**7. Declare required_capabilities and effect**

```yaml
required_capabilities:
  - sql_execution:read_only
  - llm:per_step_tier
effect:
  render_blocks: [chart, table, kpi_card]
  # outcome: { kind: none } is the default   # none | assertion | mutation | dispatch
```

`required_capabilities` is what the component needs of its runtime — resolved at dispatch as
native, realize-via, degrade, or fail. Compile adds the `llm:<tier>` of every step tier itself
(`llm:strong` and `llm:cheap` here), so list everything else. `trigger` (default `one_shot`),
`effect` (default: no render blocks, outcome `none`) and `borrowed_actions` (default empty) are
written only when they differ. `effect.render_blocks` lists the typed output blocks this
component emits (Warble ships a small stdlib: `kpi_card`, `table`, `chart`, `narrative`, `diff`).
`effect.outcome.kind` stays the stable four-value union; an `analytical` component is almost always
`none`.

## The five component families, briefly

| `type` | derived `realization_kind` | why |
| --- | --- | --- |
| `analytical` | `skill` | read-only query/render, run in-loop |
| `assertive` | `tool` | monitoring: its own tier + an alerting boundary |
| `mutating` | `gated-tool` | edits: a tool call behind a hard human-approval gate |
| `constitutive` | `gated-tool` | reads `kind: raw_source` input and proposes a scoped context mutation |
| `orchestrating` | `skill` | routes to sub-agents, called as tools |

Every family reuses the exact same `component.yml` shape — only the values in these four positions
(and the preconditions/guardrails that go with them) change. Constitutive components use
`source_introspectable` or `raw_docs_readable`, emit `effect.outcome.kind: mutation` with
`target: context`, and rely on a scoped `context_write_authz` guardrail; the mounting profile binds
their input through a `kind: raw_source` context binding. See [Components](/concepts/components) for
the full anatomy.

## Gotchas

- `component.yml` is checked with `deny_unknown_fields`: any field the schema doesn't recognize is
  a compile-time loud fail, never silently dropped.
- `manifest` is never an authoring field — it's a projection `warble manifest` derives from the
  compiled IR.
- `eval` (`{ template_ref, metrics: [...] }`) is optional; omit it entirely rather than authoring
  an empty block.

- **[Components](/concepts/components)** — The type / realization_kind / trigger / outcome anatomy.
- **[Profile schema](/reference/profile-schema)** — Every component field, exhaustively.

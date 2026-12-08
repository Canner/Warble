//! Authoring defaults and derivations: what a `component.yml` may leave out, what compile fills in,
//! and the explicit spellings that must keep meaning exactly what they meant before.
//!
//! Every test compiles in memory against a context-free profile, so nothing here depends on a
//! bound layer: the fields under test are all decided before any context is consulted.

use std::collections::HashMap;

use serde_json::{json, Value};
use warble::{ComponentFile, NoContext, ProfileFile, SlotContents};

/// Compiles one component, mounted once as `c`, under a context-free profile. `profile_extra` is
/// spliced in as top-level profile keys and `mount_extra` as extra lines under the mount entry.
fn compile_with(
    component_yaml: &str,
    profile_extra: &str,
    mount_extra: &str,
) -> Result<Value, String> {
    let profile: ProfileFile = serde_yaml::from_str(&format!(
        "profile: defaults\n{profile_extra}components:\n  - use: c\n{mount_extra}"
    ))
    .map_err(|e| e.to_string())?;
    let component: ComponentFile =
        serde_yaml::from_str(component_yaml).map_err(|e| e.to_string())?;
    let steps: HashMap<String, String> = component
        .llm_steps
        .iter()
        .map(|step| (step.name.clone(), "Do the thing.\n".to_string()))
        .collect();
    let step_contents = HashMap::from([(component.id.clone(), steps)]);
    let components = HashMap::from([(component.id.clone(), component)]);
    warble::compile(
        &profile,
        &components,
        "",
        &NoContext::default(),
        &step_contents,
        &SlotContents::default(),
    )
    .map_err(|e| e.to_string())
}

fn compile(component_yaml: &str) -> Result<Value, String> {
    compile_with(component_yaml, "", "")
}

fn node(ir: &Value) -> &Value {
    &ir["components"][0]
}

/// The shortest component the authoring spec promises compiles.
const MINIMAL: &str = r#"
id: c
llm_steps:
  - { name: answer, tier: strong, prompt_ref: steps/answer.md }
guardrails: [read_only_execution]
required_capabilities: [sql_execution:read_only, semantic_introspection]
"#;

/// [`MINIMAL`] with every default and derivable value written out.
const MINIMAL_EXPLICIT: &str = r#"
id: c
type: analytical
realization_kind: skill
binding_mode: runtime_selected
llm_steps:
  - { name: answer, tier: strong, prompt_ref: steps/answer.md }
trigger: { kind: one_shot }
guardrails:
  - { name: read_only_execution, locked: true }
required_capabilities: [sql_execution:read_only, semantic_introspection, llm:strong]
effect:
  render_blocks: []
  outcome: { kind: none }
"#;

#[test]
fn the_minimal_component_compiles_to_the_ir_of_its_explicit_equivalent() {
    let minimal = compile(MINIMAL).expect("the minimal component must compile");
    let explicit = compile(MINIMAL_EXPLICIT).expect("the explicit component must compile");
    assert_eq!(minimal, explicit);
}

#[test]
fn the_minimal_component_carries_every_default_into_the_ir() {
    let ir = compile(MINIMAL).unwrap();
    let node = node(&ir);
    assert_eq!(node["type"], json!("analytical"));
    assert_eq!(node["realization_kind"], json!("skill"));
    assert_eq!(node["trigger"], json!({"kind": "one_shot"}));
    assert_eq!(
        node["effect"],
        json!({"render_blocks": [], "outcome": {"kind": "none"}})
    );
    assert_eq!(
        node["guardrails"],
        json!([{"name": "read_only_execution", "locked": true}])
    );
    assert_eq!(
        node["required_capabilities"],
        json!([
            "sql_execution:read_only",
            "semantic_introspection",
            "llm:strong"
        ])
    );
}

/// A component body with the given extra top-level lines and nothing else optional.
fn component(extra: &str) -> String {
    format!(
        "id: c\nllm_steps:\n  - {{ name: answer, tier: cheap, prompt_ref: steps/answer.md }}\nguardrails: [read_only_execution]\n{extra}"
    )
}

// ── type ──

#[test]
fn an_omitted_type_is_analytical_and_an_authored_one_is_honoured() {
    assert_eq!(
        node(&compile(&component("")).unwrap())["type"],
        json!("analytical")
    );
    let ir = compile(&component("type: assertive\n")).unwrap();
    assert_eq!(node(&ir)["type"], json!("assertive"));
}

// ── realization_kind ──

#[test]
fn an_omitted_realization_kind_is_derived_from_type() {
    for (component_type, expected) in [
        ("analytical", "skill"),
        ("orchestrating", "skill"),
        ("assertive", "tool"),
        ("mutating", "gated-tool"),
        ("constitutive", "gated-tool"),
    ] {
        let ir = compile(&component(&format!("type: {component_type}\n"))).unwrap();
        assert_eq!(
            node(&ir)["realization_kind"],
            json!(expected),
            "type {component_type}"
        );
    }
}

#[test]
fn an_authored_realization_kind_wins_over_the_derived_one() {
    let ir = compile(&component("type: analytical\nrealization_kind: tool\n")).unwrap();
    assert_eq!(node(&ir)["realization_kind"], json!("tool"));
}

#[test]
fn a_mount_realization_kind_override_wins_over_derived_and_authored() {
    let derived = compile_with(&component(""), "", "    realization_kind: tool\n").unwrap();
    assert_eq!(node(&derived)["realization_kind"], json!("tool"));
    let authored = compile_with(
        &component("realization_kind: gated-tool\n"),
        "",
        "    realization_kind: tool\n",
    )
    .unwrap();
    assert_eq!(node(&authored)["realization_kind"], json!("tool"));
}

#[test]
fn a_type_with_no_derivable_realization_kind_must_declare_one() {
    let err = compile(&component("type: bespoke\n")).expect_err("no derivation exists");
    assert!(
        err.contains("bespoke") && err.contains("realization_kind"),
        "unexpected error: {err}"
    );
    let ir = compile(&component("type: bespoke\nrealization_kind: skill\n")).unwrap();
    assert_eq!(node(&ir)["realization_kind"], json!("skill"));
}

// ── binding_mode ──

/// `binding_mode` only reaches the IR through a bound context, so this one test binds one.
fn binding_mode_of(component_yaml: &str) -> Value {
    let profile: ProfileFile = serde_yaml::from_str(
        "profile: defaults\ncontext:\n  project: ./context/binding.yml\ncomponents:\n  - use: c\n",
    )
    .unwrap();
    let component: ComponentFile = serde_yaml::from_str(component_yaml).unwrap();
    let steps = HashMap::from([("answer".to_string(), "Do it.\n".to_string())]);
    let ir = warble::compile(
        &profile,
        &HashMap::from([("c".to_string(), component)]),
        "./warehouse",
        &warble::ExternalContext::default(),
        &HashMap::from([("c".to_string(), steps)]),
        &SlotContents::default(),
    )
    .unwrap();
    assert_eq!(
        ir["context_binding"]["binding_mode"],
        node(&ir)["context_binding"]["binding_mode"],
        "the top-level binding mode follows the first component"
    );
    node(&ir)["context_binding"]["binding_mode"].clone()
}

#[test]
fn an_omitted_binding_mode_is_runtime_selected_and_an_authored_one_is_honoured() {
    assert_eq!(binding_mode_of(&component("")), json!("runtime_selected"));
    assert_eq!(
        binding_mode_of(&component("binding_mode: pinned\n")),
        json!("pinned")
    );
}

// ── trigger ──

#[test]
fn an_omitted_trigger_is_one_shot_and_an_authored_one_is_honoured() {
    assert_eq!(
        node(&compile(&component("")).unwrap())["trigger"],
        json!({"kind": "one_shot"})
    );
    let ir = compile(&component("trigger: { kind: scheduled }\n")).unwrap();
    assert_eq!(node(&ir)["trigger"], json!({"kind": "scheduled"}));
}

// ── effect ──

#[test]
fn an_omitted_effect_has_no_render_blocks_and_no_outcome() {
    assert_eq!(
        node(&compile(&component("")).unwrap())["effect"],
        json!({"render_blocks": [], "outcome": {"kind": "none"}})
    );
}

#[test]
fn each_half_of_effect_defaults_independently_and_authored_values_are_honoured() {
    let blocks_only = compile(&component("effect: { render_blocks: [table] }\n")).unwrap();
    assert_eq!(
        node(&blocks_only)["effect"],
        json!({"render_blocks": [{"type": "table", "fields": {}}], "outcome": {"kind": "none"}})
    );
    let outcome_only = compile(&component(
        "effect: { outcome: { kind: assertion, verdict_type: v } }\n",
    ))
    .unwrap();
    assert_eq!(
        node(&outcome_only)["effect"],
        json!({"render_blocks": [], "outcome": {"kind": "assertion", "verdict_type": "v"}})
    );
}

// ── guardrails ──

#[test]
fn the_guardrails_key_stays_required() {
    let err = compile("id: c\nllm_steps:\n  - { name: answer, tier: cheap, prompt_ref: a.md }\n")
        .expect_err("guardrails is an explicit safety statement");
    assert!(err.contains("guardrails"), "unexpected error: {err}");
}

#[test]
fn an_empty_guardrail_list_is_still_accepted() {
    let ir = compile(
        "id: c\nllm_steps:\n  - { name: answer, tier: cheap, prompt_ref: a.md }\nguardrails: []\n",
    )
    .unwrap();
    assert_eq!(node(&ir)["guardrails"], json!([]));
}

#[test]
fn a_bare_string_guardrail_is_locked() {
    let ir = compile(&component("")).unwrap();
    assert_eq!(
        node(&ir)["guardrails"],
        json!([{"name": "read_only_execution", "locked": true}])
    );
}

#[test]
fn a_bare_string_guardrail_cannot_be_patched_by_a_mount() {
    let err = compile_with(
        &component(""),
        "",
        "    guardrails:\n      read_only_execution: { locked: false }\n",
    )
    .expect_err("a bare guardrail is locked");
    assert!(
        err.contains("cannot override locked guardrail"),
        "unexpected error: {err}"
    );
}

#[test]
fn a_guardrail_mapping_without_a_lock_declaration_is_locked() {
    let body = "id: c\nllm_steps:\n  - { name: answer, tier: cheap, prompt_ref: a.md }\nguardrails:\n  - { name: artifact_write, scope: \".\" }\n";
    let ir = compile(body).unwrap();
    assert_eq!(
        node(&ir)["guardrails"],
        json!([{"name": "artifact_write", "locked": true, "scope": "."}])
    );
}

#[test]
fn explicit_lock_spellings_keep_their_meaning() {
    let body = "id: c\nllm_steps:\n  - { name: answer, tier: cheap, prompt_ref: a.md }\nguardrails:\n  - { name: a, locked: true }\n  - { name: b, locked: false }\n  - { name: c, overridable: true }\n  - { name: d, overridable: false }\n";
    let ir = compile(body).unwrap();
    assert_eq!(
        node(&ir)["guardrails"],
        json!([
            {"name": "a", "locked": true},
            {"name": "b", "locked": false},
            {"name": "c", "locked": false},
            {"name": "d", "locked": true},
        ])
    );
}

#[test]
fn a_conflicting_lock_declaration_still_fails() {
    let body = "id: c\nllm_steps:\n  - { name: answer, tier: cheap, prompt_ref: a.md }\nguardrails:\n  - { name: a, locked: true, overridable: true }\n";
    let err = compile(body).expect_err("contradictory locked/overridable must fail");
    assert!(err.contains("contradictory"), "unexpected error: {err}");
}

#[test]
fn a_guardrail_mapping_still_rejects_unknown_fields() {
    let body = "id: c\nllm_steps:\n  - { name: answer, tier: cheap, prompt_ref: a.md }\nguardrails:\n  - { name: a, lockd: true }\n";
    let err = compile(body).expect_err("a misspelt key must not be ignored");
    assert!(err.contains("lockd"), "unexpected error: {err}");
}

// ── conditional / when ──

fn guarded_steps(conditional: &str) -> String {
    format!(
        "id: c\nllm_steps:\n  - {{ name: first, tier: cheap, prompt_ref: a.md }}\n  - {{ name: retry, tier: cheap, prompt_ref: a.md, {conditional}when: {{ guard: on_failure, target: first }} }}\nguardrails: [read_only_execution]\n"
    )
}

#[test]
fn a_when_guard_implies_conditional() {
    let implied = compile(&guarded_steps("")).expect("when without conditional compiles");
    let explicit = compile(&guarded_steps("conditional: true, ")).unwrap();
    assert_eq!(implied, explicit);
    assert_eq!(node(&implied)["llm_calls"][1]["conditional"], json!(true));
    assert_eq!(node(&implied)["llm_calls"][0]["conditional"], json!(false));
}

#[test]
fn conditional_false_beside_a_when_guard_fails() {
    let err = compile(&guarded_steps("conditional: false, "))
        .expect_err("conditional: false contradicts a when guard");
    assert!(
        err.contains("retry") && err.contains("conditional: false"),
        "unexpected error: {err}"
    );
}

#[test]
fn conditional_true_without_a_when_guard_still_fails() {
    let body = "id: c\nllm_steps:\n  - { name: only, tier: cheap, prompt_ref: a.md, conditional: true }\nguardrails: []\n";
    let err = compile(body).expect_err("bare conditional must still fail");
    assert!(
        err.contains("has no 'when' guard"),
        "unexpected error: {err}"
    );
}

#[test]
fn conditional_false_without_a_when_guard_is_an_unconditional_step() {
    let body = "id: c\nllm_steps:\n  - { name: only, tier: cheap, prompt_ref: a.md, conditional: false }\nguardrails: []\n";
    let ir = compile(body).unwrap();
    assert_eq!(node(&ir)["llm_calls"][0]["conditional"], json!(false));
}

// ── derived llm:<tier> capabilities ──

fn two_tier(extra: &str) -> String {
    format!(
        "id: c\nllm_steps:\n  - {{ name: plan, tier: strong, prompt_ref: a.md }}\n  - {{ name: narrate, tier: cheap, prompt_ref: a.md }}\n  - {{ name: polish, tier: strong, prompt_ref: a.md }}\nguardrails: []\n{extra}"
    )
}

#[test]
fn llm_tier_capabilities_are_derived_in_first_appearance_order() {
    let ir = compile(&two_tier("")).unwrap();
    assert_eq!(
        node(&ir)["required_capabilities"],
        json!(["llm:strong", "llm:cheap"])
    );
}

#[test]
fn declared_capabilities_keep_their_authored_order_ahead_of_derived_ones() {
    let ir = compile(&two_tier(
        "required_capabilities: [llm:per_step_tier, sql_execution:read_only, llm:cheap]\n",
    ))
    .unwrap();
    assert_eq!(
        node(&ir)["required_capabilities"],
        json!([
            "llm:per_step_tier",
            "sql_execution:read_only",
            "llm:cheap",
            "llm:strong"
        ])
    );
}

#[test]
fn a_fully_declared_capability_list_is_emitted_unchanged() {
    let declared = json!(["llm:cheap", "llm:per_step_tier", "custom", "llm:strong"]);
    let ir = compile(&two_tier(&format!("required_capabilities: {declared}\n"))).unwrap();
    assert_eq!(node(&ir)["required_capabilities"], declared);
}

#[test]
fn llm_tier_capabilities_follow_mount_tier_overrides() {
    let ir = compile_with(
        &two_tier(""),
        "",
        "    tier_overrides: { narrate: strong }\n",
    )
    .unwrap();
    assert_eq!(node(&ir)["required_capabilities"], json!(["llm:strong"]));

    let ir = compile_with(
        &component(""),
        "",
        "    tier_overrides: { answer: local }\n",
    )
    .unwrap();
    assert_eq!(node(&ir)["required_capabilities"], json!(["llm:local"]));
}

// ── shape-implied capabilities stay authored ──

#[test]
fn shape_implied_capabilities_are_not_derived() {
    // Every dispatcher implies these at resolution; compile adds only the `llm:<tier>` entries.
    let ir = compile(
        "id: c\nllm_steps:\n  - { name: a, tier: cheap, prompt_ref: a.md }\n  - { name: b, tier: strong, prompt_ref: a.md }\nguardrails: []\ntrigger: { kind: scheduled }\neffect:\n  render_blocks: [diff]\n  outcome: { kind: mutation, target: context, emits: [breach] }\n",
    )
    .unwrap();
    assert_eq!(
        node(&ir)["required_capabilities"],
        json!(["llm:cheap", "llm:strong"])
    );
}

#[test]
fn a_declared_shape_capability_keeps_its_authored_position() {
    let ir = compile(&component(
        "required_capabilities: [render_contract, llm:cheap]\neffect: { render_blocks: [table] }\n",
    ))
    .unwrap();
    assert_eq!(
        node(&ir)["required_capabilities"],
        json!(["render_contract", "llm:cheap"])
    );
}

#[test]
fn component_invocation_still_comes_last() {
    let profile: ProfileFile = serde_yaml::from_str(
        "profile: defaults\ncomponents:\n  - use: c\n  - use: c2\n    entrypoint: false\n",
    )
    .unwrap();
    let caller: ComponentFile = serde_yaml::from_str(
        "id: c\nllm_steps:\n  - { name: a, tier: cheap, prompt_ref: a.md, component_calls: [{ alias: ask, component: c2 }] }\nguardrails: []\neffect: { render_blocks: [table] }\n",
    )
    .unwrap();
    let callee: ComponentFile = serde_yaml::from_str(
        "id: c2\nllm_steps:\n  - { name: b, tier: strong, prompt_ref: b.md }\nguardrails: []\n",
    )
    .unwrap();
    let ir = warble::compile(
        &profile,
        &HashMap::from([("c".to_string(), caller), ("c2".to_string(), callee)]),
        "",
        &NoContext::default(),
        &HashMap::from([
            (
                "c".to_string(),
                HashMap::from([("a".to_string(), "x".to_string())]),
            ),
            (
                "c2".to_string(),
                HashMap::from([("b".to_string(), "y".to_string())]),
            ),
        ]),
        &SlotContents::default(),
    )
    .unwrap();
    assert_eq!(
        ir["components"][0]["required_capabilities"],
        json!(["llm:cheap", "component_invocation"])
    );
}

// ── capability_ceiling sees derived capabilities ──

const CEILING_COMPONENT: &str = "id: c\nllm_steps:\n  - { name: answer, tier: strong, prompt_ref: a.md }\nguardrails: [read_only_execution]\nrequired_capabilities: [sql_execution:read_only]\neffect: { render_blocks: [table] }\n";

fn with_ceiling(ceiling: &[&str]) -> Result<Value, String> {
    let list = ceiling
        .iter()
        .map(|c| format!("    - \"{c}\"\n"))
        .collect::<String>();
    compile_with(
        CEILING_COMPONENT,
        &format!("config:\n  capability_ceiling:\n{list}"),
        "",
    )
}

#[test]
fn a_ceiling_missing_a_derived_llm_capability_fails() {
    let err = with_ceiling(&["sql_execution:read_only", "render_contract"])
        .expect_err("llm:strong is derived and must be inside the ceiling");
    assert!(
        err.contains("requires capability 'llm:strong'") && err.contains("capability_ceiling"),
        "unexpected error: {err}"
    );
}

#[test]
fn a_sufficient_ceiling_admits_derived_capabilities() {
    // `render_contract` is implied by the render block only at dispatch, so the ceiling need not
    // list it; the derived `llm:strong` it must.
    let ir = with_ceiling(&["sql_execution:read_only", "llm:strong"])
        .expect("a ceiling covering the effective list compiles");
    assert_eq!(
        node(&ir)["required_capabilities"],
        json!(["sql_execution:read_only", "llm:strong"])
    );
}

#[test]
fn a_mount_tier_override_to_an_undeclared_tier_is_checked_against_the_ceiling() {
    // The component declares and uses only `strong`; the mount moves the step to `cheap`, so the
    // effective list gains `llm:cheap` and a ceiling written for the authored tier rejects it.
    let ceiling =
        "config:\n  capability_ceiling:\n    - \"sql_execution:read_only\"\n    - \"llm:strong\"\n";
    let mount = "    tier_overrides: { answer: cheap }\n";
    let err = compile_with(CEILING_COMPONENT, ceiling, mount)
        .expect_err("the overridden tier is outside the ceiling");
    assert!(
        err.contains("requires capability 'llm:cheap'") && err.contains("capability_ceiling"),
        "unexpected error: {err}"
    );
    compile_with(CEILING_COMPONENT, ceiling, "").expect("the authored tier is inside the ceiling");
}

// ── deserialization never invents fields ──

#[test]
fn an_unknown_top_level_key_is_still_rejected() {
    let err = compile(&component("realisation_kind: skill\n")).expect_err("misspelt key");
    assert!(err.contains("realisation_kind"), "unexpected error: {err}");
}

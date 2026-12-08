# Changelog

All notable changes to this project are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project
adheres to [Semantic Versioning](https://semver.org/) once released (see [RELEASING.md](RELEASING.md)
for the pre-1.0 policy).

## [0.22.0](https://github.com/Canner/Warble/compare/v0.21.1...v0.22.0) (2026-12-08)


### ⚠ BREAKING CHANGES

* **core:** capability_ceiling now checks the derived llm:<tier> entries too, so a ceiling that omitted a tier its components use stops compiling. Public Rust types change: ComponentFile::realization_kind is Option<String> (see ComponentFile::effective_realization_kind) and LlmStep::conditional is Option<bool> (see LlmStep::is_conditional); Guardrail now deserializes from a bare string as well as a mapping, and Trigger, Effect and Outcome implement Default.
* **core:** `ComponentFile::verb` is now `Option<String>` instead of `String`, and a component whose `verb` differs from its `id` no longer compiles; remove `verb` from component.yml.

### Features

* **core:** default and derive conventional component fields ([#232](https://github.com/Canner/Warble/issues/232)) ([a6eba44](https://github.com/Canner/Warble/commit/a6eba44eace3a3ef40c0f18ccd028099c2b82afb))


### Code Refactoring

* **core:** make id the only component identity ([#230](https://github.com/Canner/Warble/issues/230)) ([98153d8](https://github.com/Canner/Warble/commit/98153d8b0004b6e1d140e86927e1d0e4da607d07))

## [0.21.1](https://github.com/Canner/Warble/compare/v0.21.0...v0.21.1) (2026-11-09)


### Bug Fixes

* **release:** build the Apple Silicon binary on macos-15 ([253cb44](https://github.com/Canner/Warble/commit/253cb44ab04284f3a745a01a35e3f8c94b839fd9))

## [0.21.0](https://github.com/Canner/Warble/compare/v0.20.0...v0.21.0) (2026-11-09)


### Features

* **pi:** publish @warble/pi alongside the other npm dispatchers ([82342d5](https://github.com/Canner/Warble/commit/82342d578067cf4a191689b007d35f36f7198e24))


### Bug Fixes

* **release:** validate @warble/pi in dispatcher recovery and settle the wording ([41af2b0](https://github.com/Canner/Warble/commit/41af2b02ccfcc4270d122d5e980f3076b51635af))

## [0.20.0](https://github.com/Canner/Warble/compare/v0.19.0...v0.20.0) (2026-11-04)


### Features

* **pi:** import the private pi runtime and make its execution limits host-configurable ([#225](https://github.com/Canner/Warble/issues/225)) ([de31c93](https://github.com/Canner/Warble/commit/de31c9332964ad99fe0eca9cb49f2c374db1eee8))


### Bug Fixes

* **deps:** bump webpki-roots to 1.0.10 for RUSTSEC-2026-0381 ([#223](https://github.com/Canner/Warble/issues/223)) ([a9280e1](https://github.com/Canner/Warble/commit/a9280e17ece14994d7cfa7dadc72084d8e6cd7d3))

## [0.19.0](https://github.com/Canner/Warble/compare/v0.18.0...v0.19.0) (2026-10-14)


### Features

* **hub:** repair generate_dashboard layouts that violate the render contract ([#220](https://github.com/Canner/Warble/issues/220)) ([e34133f](https://github.com/Canner/Warble/commit/e34133fec8a5bec729534d4f80534b88b5468d29))

## [0.18.0](https://github.com/Canner/Warble/compare/v0.17.0...v0.18.0) (2026-10-13)


### Features

* **agent-sdk:** claude-agent-sdk 0.3 and host MCP tools for split subagents ([#219](https://github.com/Canner/Warble/issues/219)) ([5c3daff](https://github.com/Canner/Warble/commit/5c3daff26ebf7df71ed13ce7a58a0d926a9458c1))


### Bug Fixes

* isolate CLI rustdoc output from workspace docs ([#216](https://github.com/Canner/Warble/issues/216)) ([bf12284](https://github.com/Canner/Warble/commit/bf122847119f479fe09727f7a6743d1b8603783c))

## [0.17.0](https://github.com/Canner/Warble/compare/v0.16.0...v0.17.0) (2026-10-07)


### ⚠ BREAKING CHANGES

* **IR 0.9 replaces IR 0.8.** Upgrade the compiler/CLI and dispatcher readers together to
  0.17.0, with `@warble/ir-spec` 0.9.0 for npm consumers. Readers match the IR version exactly;
  regenerate stored IR and derived native files, bundles and manifests from their source profiles.
  Do not reuse 0.8 artifacts with 0.9 readers or merely change their version field. Hosts that
  validate IR themselves must update their version checks and handle nullable context bindings.
* **Profile validation is stricter.** Unknown fields in component mounts and profile context
  declarations now fail compilation. Remove stray fields. Non-null mount `config` values that
  were previously ignored are also rejected: remove them to preserve the previous behavior, or
  express intended overrides through supported mount fields and declared parameter bindings.
  See the [authoring contract](docs/spec/authoring.md) for the supported fields.

### Features

* **claude-code-cli:** add the pi:interactive native target ([#213](https://github.com/Canner/Warble/issues/213)) ([26aceda](https://github.com/Canner/Warble/commit/26aceda5a86153c2573bbc382bdb15205c704184))
* simplify harness authoring and preview native output ([#215](https://github.com/Canner/Warble/issues/215)) ([dbaf92c](https://github.com/Canner/Warble/commit/dbaf92cf40bebabbe2cf04da3a41c9973e141eb9))

## [0.16.0](https://github.com/Canner/Warble/compare/v0.15.4...v0.16.0) (2026-10-06)


### Features

* host-supplied MCP tools for chat, and a genbi_session query tool ([#211](https://github.com/Canner/Warble/issues/211)) ([72b32f2](https://github.com/Canner/Warble/commit/72b32f2f9271bae4aba436aa7b6d94659111488f))

## [0.15.4](https://github.com/Canner/Warble/compare/v0.15.3...v0.15.4) (2026-10-02)


### Bug Fixes

* **hub:** plan grouped aggregates instead of a top-N of named entities ([#209](https://github.com/Canner/Warble/issues/209)) ([3654996](https://github.com/Canner/Warble/commit/365499646036087b9b6147cb2b91c8802addc811))

## [0.15.3](https://github.com/Canner/Warble/compare/v0.15.2...v0.15.3) (2026-10-01)


### Bug Fixes

* **hub:** cite executed queries by id and drop filters from the batch terminal ([#207](https://github.com/Canner/Warble/issues/207)) ([a914e00](https://github.com/Canner/Warble/commit/a914e0069ebc886dad59c586f2edfcd0b05ae16c))

## [0.15.2](https://github.com/Canner/Warble/compare/v0.15.1...v0.15.2) (2026-09-30)


### Bug Fixes

* **hub:** resolve intent without data tools ([#205](https://github.com/Canner/Warble/issues/205)) ([5e62575](https://github.com/Canner/Warble/commit/5e625753f4d2a07d3a58585ad4cfc3395b0795c0))

## [0.15.1](https://github.com/Canner/Warble/compare/v0.15.0...v0.15.1) (2026-09-29)


### Bug Fixes

* **hub:** make batch answers parseable and keep report asks coarse ([#203](https://github.com/Canner/Warble/issues/203)) ([8057b4b](https://github.com/Canner/Warble/commit/8057b4b45d65078c0d30b40bd546bfda3fbb83a1))

## [0.15.0](https://github.com/Canner/Warble/compare/v0.14.0...v0.15.0) (2026-09-24)


### Features

* **hub:** plan a report without data authority and answer its cells in one batch ([#201](https://github.com/Canner/Warble/issues/201)) ([995f6f5](https://github.com/Canner/Warble/commit/995f6f5e7b8db6d591612fea4ac0a77eb008f195))

## [0.14.0](https://github.com/Canner/Warble/compare/v0.13.0...v0.14.0) (2026-09-22)


### Features

* emit explicit host-owned composition contracts ([#198](https://github.com/Canner/Warble/issues/198)) ([45b0da5](https://github.com/Canner/Warble/commit/45b0da5d4be7867aa17aa2e6504a68c63c4cfa73))


### Bug Fixes

* **native:** validate composition after selecting pinned entry ([#200](https://github.com/Canner/Warble/issues/200)) ([6a98c5d](https://github.com/Canner/Warble/commit/6a98c5d7ff11f4e0748568a32f426a37904416aa))
* **release:** build native verifier before publishing dispatchers ([#196](https://github.com/Canner/Warble/issues/196)) ([d524b53](https://github.com/Canner/Warble/commit/d524b53324f184d637cda973f5a21fbb4c4771ce))

## [0.13.0](https://github.com/Canner/Warble/compare/v0.12.0...v0.13.0) (2026-09-21)


### ⚠ BREAKING CHANGES

* **codex-local:** select generic transports with per-step tool bindings ([#193](https://github.com/Canner/Warble/issues/193))
* remove the lineage traversal and Warble's own severity scale ([#192](https://github.com/Canner/Warble/issues/192))
* delete the MDL adapter and stop reading a semantic format ([#188](https://github.com/Canner/Warble/issues/188))
* **cli:** retire dispatch-time knowledge injection and its flag ([#186](https://github.com/Canner/Warble/issues/186))
* **cli:** gate on the severity rank the layer supplied, not on its name ([#184](https://github.com/Canner/Warble/issues/184))

### Features

* **agent-sdk:** execute component invocations ([#187](https://github.com/Canner/Warble/issues/187)) ([28f0856](https://github.com/Canner/Warble/commit/28f0856f4a526bca5023d1961bccf86579fd9c95))
* **bird-eval:** a measured referent-discipline profile, and the disclosures its report was missing ([#190](https://github.com/Canner/Warble/issues/190)) ([e88bbda](https://github.com/Canner/Warble/commit/e88bbdaa82718d5b83eabd20198969ca6d13c980))
* **cli:** gate on the severity rank the layer supplied, not on its name ([#184](https://github.com/Canner/Warble/issues/184)) ([e9494c6](https://github.com/Canner/Warble/commit/e9494c6ff0200feb67eb4f4999e85c43a314895d))
* **codex-local:** execute isolated component invocation ([#194](https://github.com/Canner/Warble/issues/194)) ([406b16e](https://github.com/Canner/Warble/commit/406b16eabd13b4758e177f041e2b485bfcd1ee91))
* **codex-local:** select generic transports with per-step tool bindings ([#193](https://github.com/Canner/Warble/issues/193)) ([124348a](https://github.com/Canner/Warble/commit/124348aa59c0399618d946e6576665d6105d938c))
* **codex-local:** verify bound context preconditions ([#195](https://github.com/Canner/Warble/issues/195)) ([913377b](https://github.com/Canner/Warble/commit/913377b64f4fe64019bf43502624a093b31cbe81))
* compile component call authorization ([#180](https://github.com/Canner/Warble/issues/180)) ([35b92a5](https://github.com/Canner/Warble/commit/35b92a5bcb1522807619aa82fb4549f83a88657d))
* **core:** take the layer's consumer totals from its own analysis ([#183](https://github.com/Canner/Warble/issues/183)) ([08b6bd9](https://github.com/Canner/Warble/commit/08b6bd938356eef4f03b3d3dcd65201a27b5d0a6))
* **dispatch:** prepare component call closures ([#185](https://github.com/Canner/Warble/issues/185)) ([ed36406](https://github.com/Canner/Warble/commit/ed36406e1648be8f9400e65dc108564aeaa439ca))
* **hub:** compose dashboard answers through query component ([df57337](https://github.com/Canner/Warble/commit/df57337a8b50b712a4d3eb5f6c93be4b1afc1c81))
* land a component's declared assets where the agent can find them ([#177](https://github.com/Canner/Warble/issues/177)) ([0097e8a](https://github.com/Canner/Warble/commit/0097e8ab2ba311220027c7ee595862f7f6ec6b46))


### Code Refactoring

* **cli:** retire dispatch-time knowledge injection and its flag ([#186](https://github.com/Canner/Warble/issues/186)) ([1faa332](https://github.com/Canner/Warble/commit/1faa332c588c2dbc8b5075e513904de510670427))
* delete the MDL adapter and stop reading a semantic format ([#188](https://github.com/Canner/Warble/issues/188)) ([9439ead](https://github.com/Canner/Warble/commit/9439ead9736da5243a05d299f487533bb3ca4665))
* remove the lineage traversal and Warble's own severity scale ([#192](https://github.com/Canner/Warble/issues/192)) ([530da38](https://github.com/Canner/Warble/commit/530da3849114c8114f0e7032eed09fc4ce3a20f5))

## [0.12.0](https://github.com/Canner/Warble/compare/v0.11.0...v0.12.0) (2026-09-07)


### ⚠ BREAKING CHANGES

* **core:** name the host's analysis `impact`, not `blast_radius` ([#175](https://github.com/Canner/Warble/issues/175))

### Features

* **agent-sdk:** let an embedder compose enforcement instead of replacing it ([#171](https://github.com/Canner/Warble/issues/171)) ([be9385e](https://github.com/Canner/Warble/commit/be9385eae9ee4a6b1747aa0b7f111a33308f7a0c))
* **cli:** apply an overlay to the profile before compiling ([#168](https://github.com/Canner/Warble/issues/168)) ([bfa2daa](https://github.com/Canner/Warble/commit/bfa2daa702cc66274c858fc077e674562e157a6e))
* **core:** carry the host's own analysis in a prepared context document ([#173](https://github.com/Canner/Warble/issues/173)) ([a821c2c](https://github.com/Canner/Warble/commit/a821c2c5e9ebc350e44dd0b161d43779eb7192d6))
* fingerprint the prompts a dispatch sent, since the IR hash no longer can ([#176](https://github.com/Canner/Warble/issues/176)) ([7836f83](https://github.com/Canner/Warble/commit/7836f83744864cb2614f557d4c9c5bc20774c931))
* resolve prompt slots at dispatch instead of shipping the placeholder ([#174](https://github.com/Canner/Warble/issues/174)) ([57301f4](https://github.com/Canner/Warble/commit/57301f4fc370f303b563268dd2afa6162286ce6b))


### Bug Fixes

* **compile:** the profile slot messages named a narrower check than they run ([#166](https://github.com/Canner/Warble/issues/166)) ([0f9c086](https://github.com/Canner/Warble/commit/0f9c086dc6b84e3897dae5cee63d4a3b8473e026))


### Code Refactoring

* **core:** name the host's analysis `impact`, not `blast_radius` ([#175](https://github.com/Canner/Warble/issues/175)) ([d6f1b10](https://github.com/Canner/Warble/commit/d6f1b101f23f543aa736bba561a8431a4f50b580))

## [0.11.0](https://github.com/Canner/Warble/compare/v0.10.0...v0.11.0) (2026-09-04)


### Features

* **ir:** raise the IR to 0.7 — slots, asset manifests, step tool boundaries, capability ceiling ([#164](https://github.com/Canner/Warble/issues/164)) ([238db6b](https://github.com/Canner/Warble/commit/238db6b81d8dba72e1eb6ff02332efc4afa41413))

## [0.10.0](https://github.com/Canner/Warble/compare/v0.9.0...v0.10.0) (2026-09-03)


### Features

* **core:** add `kind: prepared` so a host can supply its own resolved context ([#161](https://github.com/Canner/Warble/issues/161)) ([f6bff4e](https://github.com/Canner/Warble/commit/f6bff4e467cc806094921121d9cfa45992c1af04))

## [0.9.0](https://github.com/Canner/Warble/compare/v0.8.0...v0.9.0) (2026-09-02)


### Features

* **core:** let a profile author one system prompt for every component ([#157](https://github.com/Canner/Warble/issues/157)) ([fea5ca0](https://github.com/Canner/Warble/commit/fea5ca0b0d770e4e5576cd4af1f9f8abee53554a))
* **eval:** add attestation_gate, a declarable fresh-verdict gate ([#159](https://github.com/Canner/Warble/issues/159)) ([c9c215b](https://github.com/Canner/Warble/commit/c9c215baaa8d4a079b6add4134de6745ae6d4acc))


### Bug Fixes

* **release:** verify the npm-downloaded binary against its published checksum ([#160](https://github.com/Canner/Warble/issues/160)) ([08ce11f](https://github.com/Canner/Warble/commit/08ce11fd2e27f61281f0915be4cf21dce5618a1b))

## [0.8.0](https://github.com/Canner/Warble/compare/v0.7.0...v0.8.0) (2026-09-02)


### Features

* validate step artifact dataflow and guard targets at compile time ([#152](https://github.com/Canner/Warble/issues/152)) ([11cbbf7](https://github.com/Canner/Warble/commit/11cbbf72cac4fe513908101a9396a53914bfedfd))

## [0.7.0](https://github.com/Canner/Warble/compare/v0.6.0...v0.7.0) (2026-09-01)


### ⚠ BREAKING CHANGES

* **cli:** fetch Hub components from a central release over the network ([#151](https://github.com/Canner/Warble/issues/151))

### Features

* **release:** attach Hub component library to GitHub Releases ([#149](https://github.com/Canner/Warble/issues/149)) ([858ccdb](https://github.com/Canner/Warble/commit/858ccdb15295dd74679e46ab5f90a8e9380e61e1))


### Bug Fixes

* **cli:** fetch Hub components from a central release over the network ([#151](https://github.com/Canner/Warble/issues/151)) ([437ec22](https://github.com/Canner/Warble/commit/437ec221152c32dae9abf80d5f44c58b924f1ffa))
* make monitor_freshness's assess_severity step reachable ([#148](https://github.com/Canner/Warble/issues/148)) ([d2a282c](https://github.com/Canner/Warble/commit/d2a282c7cb0a4c169b471fcadd6f10800318ba10))

## [0.6.0](https://github.com/Canner/Warble/compare/v0.5.1...v0.6.0) (2026-08-28)


### Features

* **release:** publish @warble/cli to npm with the IR-version binding ([#144](https://github.com/Canner/Warble/issues/144)) ([3b56389](https://github.com/Canner/Warble/commit/3b563892d945a119cffa6d439b3486ec45de6f44))


### Bug Fixes

* **ci:** an expression in an input description made GitHub reject the workflow ([#145](https://github.com/Canner/Warble/issues/145)) ([f686a42](https://github.com/Canner/Warble/commit/f686a42dab320cd4acf5da34d9ec3aef8774de42))

## [0.5.1](https://github.com/Canner/Warble/compare/v0.5.0...v0.5.1) (2026-08-28)


### Bug Fixes

* **release:** make the release PR title parseable back into a release ([#140](https://github.com/Canner/Warble/issues/140)) ([c05d784](https://github.com/Canner/Warble/commit/c05d7845605ca4d486b47af2cc3d2783e9752a57))
* **release:** stop naming a component the grouped release branch cannot carry ([#141](https://github.com/Canner/Warble/issues/141)) ([3e82419](https://github.com/Canner/Warble/commit/3e824190647ca0df3897db36e5d9db162f3a234f))

## [0.5.0](https://github.com/Canner/Warble/compare/v0.4.0...v0.5.0) (2026-08-27)


### Features

* **dispatch:** let a native session enter at the scope instead of one agent ([#134](https://github.com/Canner/Warble/issues/134)) ([8746a25](https://github.com/Canner/Warble/commit/8746a25a858181b4cdac42c4354001b424d00c89))
* **ir-spec:** publish the IR version as its own npm package ([#136](https://github.com/Canner/Warble/issues/136)) ([7b4108d](https://github.com/Canner/Warble/commit/7b4108dcf1bea4b0e9111d91769d7cadb2dccfd9))

## [Unreleased]

## [0.4.0] - 2026-08-26

### Changed

- **BREAKING — the native session entry is declared by the caller, not chosen by a built-in table;
  `NATIVE_SCOPE_VERSION` is now `3`.** The dispatcher previously recognized its consumers by name:
  an internal table listed which profiles were dispatchable and which verb was each one's entry
  point. A product-neutral dispatcher cannot dispatch a profile it has never been told about, and a
  consumer renaming its own component broke it. The caller now names the entry in the session scope
  descriptor and the dispatcher validates it structurally against the compiled IR.

  A scope descriptor written by a `0.3.0` host is rejected loudly at preflight. Hosts must emit
  `version: "3"` and carry the entry themselves. The `welcome_prompt()` hook and the profile-name
  and entry-verb allowlists are gone with it.

### Removed

- **The bundled product profiles are no longer part of this repository.** The four `genbi-*`
  profiles have moved to their consuming product's own repository, per the repo-topology rule that
  product profiles belong to the product and only generic components stay in the Hub. `hub/` is
  unchanged — no component was moved or deleted — and every profile still compiles unmodified from
  wherever it now lives.

  If you depended on a profile directory in this repository, point at the consumer's copy instead.
  Nothing about the profile format changed.

### Added

- **Conformance fixtures the framework owns.** Dispatcher conformance was previously anchored on a
  consumer's flagship profile, so this repository's own tests could not survive that profile leaving.
  `examples/analysis-agent` gives the Hub a multi-component base, and `examples/provision-agent` and
  `examples/propose-apply-agent` cover the setup and enrichment shapes with their own realization-kind
  mixes. `examples/monitor-agent` now also serves as the scheduled/assertive fixture.

- **Both TypeScript back-ends are publishable, and the version lockstep is enforced.**
  `@warble/codex-local` is no longer `private`, and `just publish-check` now fails the release if
  either dispatcher's manifest has drifted from the Cargo workspace version, or if either is missing
  `publishConfig.access`, `license`, `repository` or `files`. See `RELEASING.md` for which artifacts
  a given release's approved scope actually publishes.

- **`llms.txt` for the documentation site**, generated from every page's frontmatter so AI tooling
  has a single index of the docs.

### Fixed

- **`warble dispatch` no longer fails when an interactive output root does not yet exist** — the
  missing directory is created rather than reported as an error.

## [0.3.0] - 2026-08-24

### Added

- **Differentiated per-tier model binding in `warble eval run`** — `--models-config` plus inline
  `--strong` / `--cheap` / `--orchestrator`, matching `warble dispatch`'s own flag names and
  precedence. Eval could previously bind one model to all three LLM tiers or none, so on a back-end
  that dispatches live from IR (`claude-agent-sdk`) every strong step silently ran on the same model
  the flat binding named. The resolved binding threads through to the back-end adapter as a
  first-class flat-or-tiered override.

- **A `--max-turns` knob for the SDK back-end**, so turn count can be isolated as a variable when
  comparing back-ends with different defaults. The trace cache key grows only when the flag is
  present, keeping existing uncapped entries valid, and the flag loud-fails against a back-end with
  no turn-budget knob rather than being silently ignored.

- **Output-level instability, not just verdict flips.** Repeated sampling now reports an
  `output_unstable_cases` aggregate distinct from `flaky_cases`, and surfaces the answer
  distribution for output-unstable cases too — a question that returns a different wrong answer
  every run but never flips its (failing) verdict was previously invisible. On the one repeated-
  sampling dataset available, verdict flips were 1/15 while output divergence was 5/15.

- **Ask components on the `codex-local` back-end** in eval, with table rows normalized before
  comparison so formatting differences don't read as wrong answers.

### Removed

- **`config.tier_policy` — removed, and `warble_ir_version` bumped to `0.6`.** The profile-level
  `config` block no longer accepts `tier_policy`, and the IR emits `"config": {}`. The field was
  inert: no back-end ever read it, its value was never validated against any vocabulary, and
  compiling the same profile with `cost_sensitive`, `null`, or an invented string produced
  byte-identical dispatch output — so a profile declaring it advertised cost control it did not
  have. All eleven bundled profiles dropped the key; none changes behavior.

  It was removed rather than wired up because the rule it needs does not exist and the obvious
  rule is measurably wrong: eval shows a blanket downgrade of `answer_query` is free on a clean
  schema (no accuracy lost, ~3× cheaper) and costly on a messy one (execution accuracy 0.93 →
  0.60). Which steps are safe to downgrade is a property of the bound context, not of the profile.
  Use a mount's `tier_overrides` for per-step control; see `docs/spec/ir-schema.md`
  (`config` — emptied in 0.6) for the full rationale.

  The `config` block itself stays, empty, so future profile-level config is an additive change
  rather than the reintroduction of a removed key.

- **Every stored `0.5` artifact must be regenerated.** Per the IR version contract, back-ends
  exact-match `warble_ir_version`: a committed `ir.golden.json`, `vercel` bundle, or `codex-local`
  manifest built against `0.5` is now rejected loudly at load time. All in-tree goldens, fixtures,
  bundles, and manifests are regenerated in this change.

### Fixed

- **A per-step LLM tier is now honored regardless of realization kind.** `llm:per_step_tier` was
  derived only when a component's `realization_kind` was `skill`, so a `gated-tool` or `tool`
  component declaring divergent step tiers had its authored tiers silently collapsed by every
  back-end — 3 of the 8 shared hub components (`bootstrap_mdl`, `edit_pipeline`,
  `enrich_knowledge`) were affected in practice. Both the capability derivation and the per-step
  split predicate are now driven purely by IR shape in all three back-ends.

- **A failed `claude-code-cli` eval invocation says why it failed.** The adapter collapsed "the
  process never started" and "the process exited non-zero" into an empty reason, discarding the
  spawn error and the CLI's stderr. An environment failure — an expired credential, a binary
  missing from the run PATH, a refused workspace — therefore reached the committed report as every
  case scoring 0.000 against a 1.000 baseline, indistinguishable from the model answering
  everything wrong, with the actual cause recorded nowhere.

- **The bundled jaffle example declares its three relationships again.** Its `relationships.yml`
  was still the original bare list, and the two shapes do not degrade equally against the `wren`
  CLI's keyed `relationships:` mapping: an older CLI ignores a bare list silently — reporting
  success while emitting a manifest with zero relationships — and a newer one rejects it as a hard
  validation error. The three joins (orders→customers, raw_orders→raw_customers,
  raw_orders→raw_items) are restored in the keyed form, which builds on both.

## [0.2.0] - 2026-08-16

### Added

- **Codex local back-end** — a fourth dispatch target backed by the Codex app-server protocol,
  with persistent sessions, model-catalog discovery, IR-driven multi-agent Ask and dashboard
  execution, Setup and context-enrichment flows, and typed event/render contracts. The package
  remains private and is versioned in lockstep with the rest of the workspace.

- **Native interactive sessions** — Claude Code and Codex launch specifications now carry an
  explicit purpose, bounded scope, least-privilege Wren/MCP discovery, typed Setup recovery, and
  retained answer/dashboard delivery. Emitted agents receive one profile-level session envelope,
  scope prompt, and `RUN.md`, with deterministic snapshots guarding the complete emitted tree.

- **Runtime semantic-context injection** — dispatchers can receive schema plus knowledge at run
  time without rebuilding the compiled profile. A new `genbi-enrich-context` profile provides
  read-only inspection and host-mediated enrichment proposals, while `genbi-monitor` adds
  scheduled freshness checks.

- **Expanded eval tooling** — back-end-aware runner adapters, repeated sampling, trace caching,
  compliance-version validation, live freshness-pair scoring, pinned Driftwood fixtures, and
  committed GenBI/Driftwood goldens. Pull requests that change emitted agent context are covered
  by a byte-for-byte structural snapshot without forcing paid model calls on every dispatcher PR.

- **Provider composition and authenticated model catalogs** — capabilities are resolved from
  provider fragments instead of target-specific component names, with consistent loud-fail walls
  across Rust, Claude Agent SDK, and Codex back-ends.

- **`warble_ir_version` bumped to `0.4`** — `bind:` values authored on a profile mount now actually
  reach the IR. Each component node gains an additive `binds` facet (present only when the
  component has at least one profile-bound param) carrying the *effective* value for every such
  param: the mount-supplied value, or else the param's declared `default`. `context_precondition[].args`
  may reference a bound param with `$param:<name>`, which compile now resolves to that effective
  value before evaluating the predicate (previously this template was never substituted, so
  `binding_mode: pinned` was unimplemented). An unsupplied optional bind with no default resolves
  to nothing, which loud-fails the referencing precondition as unanswerable rather than evaluating
  against an empty value; `$param:` naming an undeclared param is a compile-time error.
  `model_has_timestamp` now honors a pinned `args.model` the same way `metric_additive` honors a
  pinned metric, instead of only ever answering existentially.

- **Components may now author an optional `brief`** — a free-form string shared across every step
  of a component, rendered with the same `{{project}}` / `{{project_name}}` placeholder
  substitution as step prompts and emitted once on the IR node (not per-step). Every back-end that
  assembles a system prompt places it in the same spot — after the machine-generated preamble,
  before the body — on the driver and on every subagent; the `vercel` back-end carries it onto
  `AgentBundle.brief` for the harness to place. A profile mount may override a component's `brief`
  wholesale (`components[].brief`, never merged). A component with no `brief` compiles to IR
  byte-identical to before this field existed. Since `component.yml` is parsed with
  `deny_unknown_fields`, a component that authors `brief` will **loud-fail on an older warble
  binary** that does not yet recognize the field — see `docs/spec/authoring.md`.

- **`warble_ir_version` bumped to `0.5`** — the `brief` addition above is a shape change to the
  IR (a new optional field on the component node), and per the IR version contract in
  `docs/spec/ir-schema.md`, any change to the IR shape requires a version bump, including a purely
  additive one. Every lockstep-checked location (`core`'s emitted literal, every back-end's
  `SUPPORTED_IR_VERSION(S)` and advisory `MIN`/`MAX_SUPPORTED_IR_VERSION` pair, and this spec
  document's own title) now names `0.5`, and every committed golden IR, conformance fixture, and
  emitted bundle/manifest snapshot has been regenerated against it. Anything built against a
  compiled `0.4` IR (a saved `ir.golden.json`, a `vercel` bundle, a `codex-local` manifest) must be
  regenerated — a stale `0.4` artifact will be rejected by every back-end, loudly, at load time.

- **`@warble/claude-agent-sdk` is now publishable to npm** — first-publication metadata
  (`publishConfig.access: public`, `repository.directory`, `homepage`, `bugs`, `keywords`,
  `engines.node`), a `prepublishOnly` script gating `check-types` + `build` + `test` so a
  stale/missing `dist/` can never ship, and a clearer, actionable error when the `warble` binary
  isn't found on `PATH` (names `cargo install warble-cli`, the one channel that's genuinely public
  and needs no authentication — `@warble/claude-agent-sdk` deliberately does not depend on
  `@warble/cli`, which is unpublished and would need an authenticated GitHub Release download from
  this private-until-launch repo). No `npm publish` has been run yet; this only makes the package
  ready to publish.

### Fixed

- Native interactive output is presented conversationally while preserving structured answers and
  dashboard artifacts for follow-ups. Setup terminals now enforce their exact JSON and string-slot
  contracts, and test-only transport timeouts no longer race the runner's production timeouts.
- Interactive context-enrichment proposals now use the host submission channel without changing
  the byte-exact headless JSON delivery contract or granting project-write authority.
- Profile-level scope artifacts are emitted exactly once, and generated `RUN.md` files no longer
  diverge between components.
- **`dispatcher/vercel`** — a `when` guard on a conditional step whose guard string falls outside
  the closed vocabulary (`on_failure`/`on_flag`/`on_missing`), or a step declaring
  `conditional: true` with no `when` at all (or vice versa), now fails loudly at emit time instead
  of being silently folded into a realization it doesn't match (invariant #1). Guard shapes already
  in the closed vocabulary — including `on_flag`/`on_missing` and non-adjacent `on_failure`, which
  realize as `GuardedSkip` — are unaffected.
- **`claude-agent-sdk`: a `wren`-prefixed compound Bash command could hide a `.env` read past the
  read-only guard** (e.g. `wren --version && cat .env`), on both the runtime (`guardrails.ts`) and
  `emit --standalone`'s inlined copy of the same guard. The runtime path is now enforced through a
  `PreToolUse` hook (`canUseTool` alone does not see an in-cwd `Read` in the real SDK), and the
  inlined `--standalone` guard now carries the same dotenv-read denylist, checked first. A
  behavioral test (`tests/guard-drift.test.ts`) now runs both guard implementations against a
  shared case table and fails if either one falls out of sync with the other, or if the runtime
  guard grows new denial behavior the standalone copy hasn't caught up to.

## [0.1.0] - 2026-07-30

Initial public release. Warble compiles a declarative profile (components + guardrails + config,
bound to a semantic context) into a language-neutral IR, then dispatches that IR onto a runtime
target through a thin, swappable back-end.

### Added

- **Front-end compiler** (`core`) — parses a profile + its mounted components + a context binding,
  merges component defaults with profile overrides, validates the result, and emits the IR
  (`warble_ir_version: 0.3`). Sans-IO: the host supplies file contents through a `ContextLoader`
  trait, which is what lets the same compiler target native, WASM, and language bindings unchanged.
- **`warble` CLI** (`cli`) — `compile · dispatch · render · manifest · eval · blast-radius ·
  mcp-serve`.
- **Two Rust back-ends**, each consuming the same IR:
  - `claude-code-cli` — emits static Claude Code agent files (`.claude/agents/*.md`); the v1
    reference back-end, folded into the `warble` binary.
  - `vercel` — emits a deployable bundle for a serverless host, composed from provider fragments.
- **One TypeScript back-end**, `claude-agent-sdk` (npm package `@warble/claude-agent-sdk`) — drives
  the Claude Agent SDK's in-loop `query()` at runtime from the same IR, with no Rust dependency.
- **MDL (Modeling Definition Language) context adapter** (`bindings/mdl-context`) — loads a
  semantic-layer project into the context manifest the compiler consumes; the only crate in the
  workspace with a published (non-dev) dependency on a semantic-format library.
- **Hub component library** (`hub/components/`) — eight reusable, portable components shared across
  profiles: `answer_query`, `bootstrap_mdl`, `edit_pipeline`, `enrich_knowledge`, `explain_change`,
  `explore_model`, `generate_dashboard`, `monitor_freshness`.
- **Two shipped profiles** — `genbi-default` (the flagship profile, mounting its components from the
  Hub rather than owning its own component library) and `genbi-setup` (agentic onboarding: connects
  a new data source and builds its semantic layer, ahead of `genbi-default`).
- **Fine-grained context binding** — the compiler evaluates each component's declared
  `context_precondition`s against the bound semantic layer (not just vocabulary membership), and
  the IR carries both the introspection result and the per-predicate evaluation outcome.
- **`blast_radius` analysis** — transitive downstream lineage closure over the semantic layer,
  exposed as read-only analysis and as an enforcement gate on mutating changes.
- **Typed render contract** — a stdlib of render-block types (`kpi_card`, `table`, `chart`,
  `narrative`, `diff`) with a reference HTML renderer and a markdown degrade path.
- **Eval tooling** (`eval/compare`, `eval/runner`) — result-set comparison against golden
  expectations, and a Pareto runner that replays golden questions through a dispatched agent under
  tier→model bindings.
- **IR version enforcement** — every back-end validates the incoming `warble_ir_version` against
  its own supported version and loud-fails, naming both the rejected and the supported version, on
  a mismatch. See [`docs/spec/ir-schema.md`](docs/spec/ir-schema.md#ir-version-compatibility) and
  [RELEASING.md](RELEASING.md) for the versioning policy this enforces.

### Known limitations

- **No Windows support.** The `warble` binary is not built, released, or supported on Windows.
  Two concrete gaps in the current code make this more than a missing CI leg:
  `dispatcher/claude-code-cli/src/emit/hybrid.rs` emits Unix shebangs and `.sh` wrapper scripts
  into runtime artifacts, and `eval/runner/src/lib.rs`'s `Command::new("claude")` doesn't resolve
  the `.cmd` shim npm installs on Windows. Both would need real portability work, not just a build
  target, before a Windows release could ship.
- **No static `musl` binaries.** Only glibc Linux targets
  (`x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`) are built. A static-linked `musl`
  target (e.g. `x86_64-unknown-linux-musl`) hasn't been evaluated against this workspace's
  dependencies (notably the DataFusion-based crates) and isn't part of the current release surface.

[Unreleased]: https://github.com/Canner/Warble/compare/v0.4.0...HEAD
[0.4.0]: https://github.com/Canner/Warble/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/Canner/Warble/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/Canner/Warble/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/Canner/Warble/releases/tag/v0.1.0

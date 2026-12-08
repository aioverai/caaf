# Guidance for coding agents

Before changing the project, read `README.md`, `PRODUCT_DIRECTION.md`, `ARCHITECTURE.md`, `spec/design-v1.md`, and `CONTRIBUTING.md` for the current scope and model semantics.

## Project principles

- Keep the core deterministic, small, and language-neutral. Rust is the current reference implementation; adapters must preserve the model's semantics.
- Treat the JSON design as the source for concepts, actions, contracts, synchronizations, and model-derived UI. Do not hard-code example-specific concepts or fields into the browser interface. Keep demo handler data in `examples/agent-workspace.demo.json`, separate from rendering and composition logic.
- Keep concepts meaningful and few. Fields remain data, actions remain behavior, and implementation details do not become concepts without a distinct responsibility or invariant.
- Express domain coordination through declared `when` / `then` synchronizations. Ordinary implementation code may use normal control flow internally.
- Keep effects and approval boundaries explicit. A `write` function must require approval under the current schema.
- Be precise about current capabilities: `check` validates a model; `plan` previews a direct declared handoff; CLI `run` and the browser panel use the shared Rust runtime with fixture-defined simulated handlers and ask for approval before the simulated write step. They do not call an LLM or application code, modify a workspace, or persist state.
- Keep runtime orchestration in `src/runtime.rs`. Browser presentation may render its signals and provide handler results or user approval, but must not independently dispatch synchronizations or apply model state transitions. Build the WASM bridge with `./scripts/build-wasm.ps1` after runtime or bridge changes.
- Do not describe the demo harness as a portable runtime or claim real LLM/application bindings. Update these limits when capabilities change.

## When changing the model

- Update `spec/design-v1.md`, relevant examples, CLI behavior, and documentation together when changing schema semantics.
- Keep examples small and focused on a real agent or human-machine coordination problem. Preserve the Commerce example as a separate basic flow.
- Make validation errors identify the concept, function, action, or synchronization that violates its contract.

## Local checks

Use the relevant commands from `CONTRIBUTING.md` for the files changed. At minimum, validate changed design examples with `cargo run --locked -- check <design.json>`. When changing `web/app.js`, run `node --check web/app.js`.

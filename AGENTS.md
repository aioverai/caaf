# Guidance for coding agents

Before changing the project, read `README.md`, `PRODUCT_DIRECTION.md`, `ARCHITECTURE.md`, `spec/design-v1.md`, and `CONTRIBUTING.md` for the current scope and model semantics.

## Project principles

- Keep the core deterministic, small, and language-neutral. Rust is the current reference implementation; adapters must preserve the model's semantics.
- Treat the JSON design as the source for concepts, actions, contracts, synchronizations, and model-derived UI. Do not hard-code example-specific concepts or fields into the browser interface.
- Keep concepts meaningful and few. Fields remain data, actions remain behavior, and implementation details do not become concepts without a distinct responsibility or invariant.
- Express domain coordination through declared `when` / `then` synchronizations. Ordinary implementation code may use normal control flow internally.
- Keep effects and approval boundaries explicit. A `write` function must require approval under the current schema.
- Be precise about current capabilities: `check` validates a model; `plan` previews a direct declared handoff. Neither invokes application functions, executes an agent, changes a workspace, nor persists concept state.
- Do not add runtime, LLM, or application-binding claims to documentation until those capabilities exist and their semantics are specified.

## When changing the model

- Update `spec/design-v1.md`, relevant examples, CLI behavior, and documentation together when changing schema semantics.
- Keep examples small and focused on a real agent or human-machine coordination problem. Preserve the Commerce example as a separate basic flow.
- Make validation errors identify the concept, function, action, or synchronization that violates its contract.

## Local checks

Use the relevant commands from `CONTRIBUTING.md` for the files changed. At minimum, validate changed design examples with `cargo run --locked -- check <design.json>`. When changing `web/app.js`, run `node --check web/app.js`.

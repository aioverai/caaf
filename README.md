# CaaF

**CaaF makes agent actions understandable and reviewable through concept contracts.**

When an agent acts across tools and domain boundaries, people need to understand what it plans to change, what data it will use, and where approval is required. CaaF describes that flow as connected concepts, typed function contracts, state transitions, and explicit effects, so the handoff can be inspected before an adapter executes it.

**Concepts as a Function (CaaF)** is a language-neutral model for describing that behavior as **concepts, state, actions, function contracts, and `when` / `then` synchronizations**. The Rust prototype validates models, previews handoffs, and includes a bounded demo harness for exploring an agent task and its approval boundary.

## Background and scope

CaaF builds on the established concept-design and synchronization line of work, including Eagon Meng and Daniel Jackson's [“What You See Is What It Does”](https://arxiv.org/abs/2508.14511). CaaF does not claim to originate concept design or synchronization-based composition.

This repository explores a small Rust implementation with a JSON design model, static contract checks, event-plan previews, and an experimental demo harness. The CLI and browser both use the exported Rust library runtime; the browser calls it through WebAssembly. The harness defaults to fixed, simulated handlers. An optional native CLI adapter can use OpenRouter to draft `Agent.plan`; it does not call application code or write files. The browser/WASM harness remains fixture-only. CaaF does **not** inspect application source or prove that a running application follows the model; real application adapters are not implemented. The [MIT sync-engine](https://github.com/mit-sdg/sync-engine) is related work with a more complete TypeScript engine and design-to-implementation checks. CaaF's distinct user value is still a hypothesis to validate, not an established advantage.

## Try the model

With Rust/Cargo installed, run these commands from the repository root:

```sh
cargo run -- check examples/commerce.json
cargo run -- plan examples/commerce.json Order.submit --event amount=42 --event order_id=ord-001
cargo run -- check examples/agent-workspace.json
cargo run -- plan examples/agent-workspace.json Task.submit --event task_id=task-42 --event instruction=prepare-release --event workspace_id=repo-1
cargo run -- plan examples/agent-workspace.json Agent.plan --event task_id=task-42 --event workspace_id=repo-1 --event plan_id=plan-7 --event summary=release-plan --event affected_resources=CHANGELOG.md --event proposed_changes=update-changelog --event risk=low
cargo run -- run examples/agent-workspace.json Task.submit --input instruction=prepare-release --input workspace_id=repo-1
```

The `plan` commands preview declared handoffs. `run` sends the task through the harness: it prints a plan, pauses before `Workspace.apply`, and asks you to type `approve`. Any other response closes the valve. Workspace changes are always simulated. By default, `Agent.plan` uses the checked-in fixture; opt in to a live plan draft with the native CLI setup below. State is held in memory for that run only. The Commerce example remains as a smaller domain flow.

### Optional OpenRouter plan adapter (native CLI)

The browser/WASM build does not receive API keys and continues to use fixture handlers. For a live `Agent.plan` draft in the native CLI, copy `.env.example` to `.env`, add your OpenRouter key, and set `CAAF_LLM_MODE=openrouter`. `.env` is ignored by Git; only the blank `.env.example` is tracked. `CAAF_LLM_MODEL` defaults to `openrouter/free` and can be changed to a model identifier supported by your account. The adapter sends only the task instruction and workspace identifier to the configured provider. The plan is untrusted proposal text; the approval prompt remains before the simulated `Workspace.apply` step.

PowerShell setup from the repository root:

```powershell
Copy-Item .env.example .env
notepad .env
cargo run --locked -- run examples/agent-workspace.json Task.submit --input instruction=prepare-release --input workspace_id=repo-1
```

Edit `.env` locally to set `CAAF_LLM_MODE=openrouter` and your `OPENROUTER_API_KEY`. Never paste the key into chat, source files, or a committed file. Keep `CAAF_LLM_MODE=fixture` to use the deterministic offline demo.

In the plumbing metaphor, synchronizations are pipes, the harness carries typed events and state through registered handlers, and the approval prompt is a valve for effects. This first valve is an interactive demo gate; durable, tamper-resistant approval is future work.

The [browser explorer](#local-model-explorer) renders concepts, contracts, and connections from that same model. Its local run panel calls the same Rust runtime as the CLI through WebAssembly, uses the `examples/agent-workspace.demo.json` fixture for simulated handler outputs, and pauses at the same approval boundary. The browser adapter presents core signals; it does not dispatch the flow itself. See [`spec/runtime-v1.md`](spec/runtime-v1.md) for the API boundary.

## What CaaF is for

- Describe domain behavior as explicit, composable concepts.
- Validate references, function contracts, state transitions, effects, and synchronization mappings.
- Explore behavior through deterministic execution traces as the engine grows.
- Connect the same model to applications, programming languages, Git/CI, visual tools, or AI clients through optional adapters.

Models should stay small and meaningful: values remain fields, steps remain actions, and a new concept earns its place by owning a distinct behavior or domain boundary. See [CaaF's design principles](PRODUCT_DIRECTION.md#design-principles) and [contribution guide](CONTRIBUTING.md).

The core defines the model's semantics. Adapters connect those semantics to a programming language, application, or tool without redefining them. AI can help author or explain a model, but it does not silently change its meaning or replace deterministic validation.

## Current state

CaaF is an early prototype. The Rust CLI parses and validates a JSON design, previews a direct `when` / `then` handoff, routes changed Git paths to declared guidance, and delegates demo-flow orchestration to the exported Rust runtime library. The browser calls that same library through the generated WASM bridge. The native CLI can optionally call OpenRouter for `Agent.plan`; other handlers remain simulated, workspace writes are not performed, and state is not persisted. The browser remains fixture-only. Real application adapters are not implemented.

Git integration is an optional adapter and is currently used for private project dogfooding. It is not the product's purpose or a requirement for using CaaF. The [product direction](PRODUCT_DIRECTION.md) and [architecture](ARCHITECTURE.md) describe the intended core and staged path.

## Try the prototype

```sh
cargo run -- check examples/caaf-self.json
cargo run -- gate examples/caaf-self.json --base main
cargo run -- plan examples/commerce.json Order.submit --event amount=42 --event order_id=ord-001
```

`check` validates the example model. `gate` compares `<git-ref>...HEAD` with the path mappings in the supplied design and reports mapped or unmapped paths. The checked-in example is only a dogfooding contract for this repository; it is not a ready-made model for another project.

`plan` shows how an emitted event follows matching `when` / `then` synchronizations, including mapped inputs, declared effects, approval boundaries, and state transitions. It does not invoke function implementations or change state. Start with [`examples/agent-workspace.json`](examples/agent-workspace.json) for an agent and human review flow, or see [`examples/commerce.json`](examples/commerce.json) for the smaller domain example.

## Local model explorer

The browser explorer draws concepts, actions, state transitions, and `when` / `then` connections directly from a CaaF JSON design. It can load the included examples or a local JSON file. **Run the composed flow** uses the same Rust runtime compiled to WebAssembly as the CLI, while the browser supplies the simulated handler response and displays the approval request. The demo handler only simulates the workspace change; no files or external services are touched. The browser checks the model's basic shape; `cargo run -- check <design.json>` remains the full contract validator.

Build the shared runtime for the browser (first time only, with Rust installed):

```powershell
cargo install wasm-bindgen-cli --version 0.2.130 --locked
.\scripts\build-wasm.ps1
```

From the repository root, start the static local server:

```powershell
python -m http.server 4173 --bind 127.0.0.1
```

Then open <http://127.0.0.1:4173/web/>. Stop the server with `Ctrl+C` in PowerShell.

Exit codes: `0` for a valid design / covered paths, `1` for design errors or unmapped changed paths, `2` for command or file errors.

## Model shape

```text
design = concepts + functions + synchronizations
concept = state + actions
action = observable inputs/outputs + state transitions + function contract
synchronization = when source action emits an event, then invoke target action with explicit mapping
```

Concept coordination is expressed with `when` / `then` synchronizations and explicit state transitions. Imperative control flow belongs inside an implementation function, not in the domain model. The current JSON format supports a small primitive type vocabulary (`string`, `number`, `boolean`); conditional guards are not implemented yet. The shared runtime currently uses only the fixed agent-workspace demo handlers.

See [`examples/caaf-self.json`](examples/caaf-self.json) for the current design format in use.

## Language independence

Rust is the initial reference implementation. Node.js and Python bindings, shared conformance examples, execution traces, and MCP support for AI clients are planned. They are future work, not current prototype capabilities. See [`spec/design-v1.md`](spec/design-v1.md).

## Contributing

CaaF is an early prototype, and contributions that make its model semantics clearer, its validation more reliable, or its first-use experience simpler are especially useful. See [`CONTRIBUTING.md`](CONTRIBUTING.md) for the local checks and contribution workflow.

## License

Licensed under the Apache License, Version 2.0. See [`LICENSE`](LICENSE).

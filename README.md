# CaaF

**Concepts as a Function: a language-neutral model for describing and exploring composed behavior.**

CaaF makes a domain explicit as **concepts, state, actions, function contracts, and synchronizations**. Its goal is to help developers understand how behavior is composed, validate that model, and progressively execute it through a small core with consistent semantics across languages and tools.

For example, a commerce model can define an `Order` concept, its states and actions, a `Payment` concept, and a connection such as `when Order.submit` then `Payment.authorize`. The model shows what happens and how the concepts connect without making one implementation language the source of meaning.

## What CaaF is for

- Describe domain behavior as explicit, composable concepts.
- Validate references, function contracts, state transitions, effects, and synchronization mappings.
- Explore behavior through deterministic execution traces as the engine grows.
- Connect the same model to applications, programming languages, Git/CI, visual tools, or AI clients through optional adapters.

The core defines the model's semantics. Adapters connect those semantics to a programming language, application, or tool without redefining them. AI can help author or explain a model, but it does not silently change its meaning or replace deterministic validation.

## Current state

CaaF is an early prototype. The Rust CLI parses and validates a JSON design, previews a declared event's direct `when` / `then` calls, and can route changed Git paths to guidance declared in the design. The preview does not invoke function implementations or change state. CaaF does **not** yet execute domain action flows, persist concept state, bind function contracts to arbitrary application code, or provide language adapters.

Git integration is an optional adapter and is currently used for private project dogfooding. It is not the product's purpose or a requirement for using CaaF. The [product direction](PRODUCT_DIRECTION.md) and [architecture](ARCHITECTURE.md) describe the intended core and staged path.

## Try the prototype

```sh
cargo run -- check examples/caaf-self.json
cargo run -- gate examples/caaf-self.json --base main
cargo run -- plan examples/commerce.json Order.submit --event amount=42 --event order_id=ord-001
```

`check` validates the example model. `gate` compares `<git-ref>...HEAD` with the path mappings in the supplied design and reports mapped or unmapped paths. The checked-in example is only a dogfooding contract for this repository; it is not a ready-made model for another project.

`plan` shows how an emitted event follows matching `when` / `then` synchronizations, including mapped inputs, declared effects, approval boundaries, and state transitions. It does not invoke function implementations or change state. See [`examples/commerce.json`](examples/commerce.json) for a small domain example.

## Local model explorer

The read-only browser explorer draws concepts, actions, state transitions, and `when` / `then` connections directly from a CaaF JSON design. It can load the included examples or a local JSON file. The browser checks the model's basic shape; `cargo run -- check <design.json>` remains the full contract validator.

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

Concept coordination is expressed with `when` / `then` synchronizations and explicit state transitions. Imperative control flow belongs inside an implementation function, not in the domain model. The current JSON format supports a small primitive type vocabulary (`string`, `number`, `boolean`); conditional guards and runtime execution are not implemented yet.

See [`examples/caaf-self.json`](examples/caaf-self.json) for the current design format in use.

## Language independence

Rust is the initial reference implementation. Node.js and Python bindings, shared conformance examples, execution traces, and MCP support for AI clients are planned. They are future work, not current prototype capabilities. See [`spec/design-v1.md`](spec/design-v1.md).

## License

Licensed under the Apache License, Version 2.0. See [`LICENSE`](LICENSE).

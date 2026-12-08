# CaaF design model v1

This versioned JSON format is the language-neutral description of a composed domain model. The reference engine validates its structure and defines shared semantics for future execution and adapters. The current executable example is [`../examples/caaf-self.json`](../examples/caaf-self.json).

## Model

- A **concept** owns its observable actions and any state it declares.
- An **action** declares typed inputs and outputs, the function contract it uses, and explicit state transitions.
- A **function** declares the input/output contract for an implementation and its effect class (`none`, `read`, or `write`). A write effect must declare that approval is required.
- A **synchronization** connects a source action event (`when`) to a target concept action (`then`) and maps event outputs to target inputs.
- The `path` selector on a source event is an optional Git adapter extension. It is not required to model or use CaaF concepts.

Domain coordination is declarative. Authors express it with `when` / `then` and explicit state transitions, rather than project-specific imperative `if` / `else` branches in the design file. An implementation function may use ordinary control flow internally.

## Interoperability rules

- JSON field names and primitive type names are stable within this schema version.
- Adapters preserve the contract's action, state, effect, and synchronization meanings; they do not reinterpret them per language or model vendor.
- Shared examples and conformance cases are the compatibility test for every adapter.
- Unknown schema versions, action references, state names, mappings, and effect classes fail closed.
- Git path routing, where used, is an adapter behavior and must not become a prerequisite for the core model.

## Scope of v1

The current prototype parses and validates the model, previews direct synchronization calls for a supplied event, offers a Git path gate for dogfooding, and includes a bounded CLI demo harness for the agent-workspace example. That harness traverses fixed simulated handlers and keeps state in memory for one run; it does not call an LLM or application code, write files, or persist state. Its interactive approval prompt is a local demonstration, not a portable authorization protocol. Conditional guards, full runtime semantics, and cross-language adapter protocols must be specified before implementations depend on them.

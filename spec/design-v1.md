# CaaF design contract v1

This versioned JSON format is the language-neutral contract shared by the engine and future language adapters. The executable example is [`../examples/caaf-self.json`](../examples/caaf-self.json).

## Model

- A **concept** owns its observable actions and any state it declares.
- An **action** declares typed inputs and outputs, the implementation function it uses, and explicit state transitions.
- A **function** declares the action implementation's input/output contract and its effect class (`none`, `read`, or `write`). A write effect must declare that approval is required.
- A **synchronization** connects a source action event (`when`) to a target concept action (`then`) and maps event outputs to target inputs.
- A path-filtered `when` synchronization can route a Git change to the concept whose contract should review it. Unmatched paths fail the contribution gate unless explicitly ignored.

Business behavior is declarative. Authors express coordination with `when` / `then` and state transitions, not project-specific imperative `if` / `else` branches in the design file. The engine implementation may use ordinary control flow internally.

## Interoperability rules

- JSON field names and primitive type names are stable within this schema version.
- Adapters preserve the contract's action, state, and effect meanings; they do not reinterpret them per language or model vendor.
- Shared examples and conformance cases are the compatibility test for every adapter.
- Unknown schema versions, action references, state names, mappings, and effect classes fail closed.

Conditional guards and a cross-language action invocation transport are not part of v1 yet. They will be specified before an adapter depends on them.

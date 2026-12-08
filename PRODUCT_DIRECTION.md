# CaaF product direction

## Product purpose

CaaF is a language-neutral way to describe and explore how a domain works. A CaaF model makes a system's concepts, state, observable behavior, functions, and connections explicit. The small CaaF engine can validate that model and, over time, execute its declared behavior consistently across programming languages and tools.

The product is about making composed actions understandable across agents, tools, and people. A model should reveal what an agent is proposing, what state and data it touches, and where a person must review or authorize an effect. Git integration is one possible adapter that can use a model; it is not the product's purpose. Using CaaF to develop CaaF is private dogfooding and should not shape the public product promise.

## Research lineage and current distinction

CaaF is informed by the concept-design and synchronization work of Daniel Jackson, Eagon Meng, and others; it is an implementation and product exploration, not a claim to have originated that architecture. The current prototype focuses on a Rust CLI and JSON model for design-time contract validation and direct event-plan previews. It does not yet connect those declarations to application code, while related implementations already explore that connection. A smaller, language-neutral design/checking workflow may be useful, but that advantage remains unvalidated until external developers try it against real workflows and alternatives.

## Example

An agent-assisted workspace task could describe:

- `Task` with a lifecycle from new to in-progress to complete;
- `Agent` actions that plan a proposed change and verify its result;
- a `Workspace` action that applies a proposed change and requires human approval;
- synchronizations that carry the task, plan, and verification result between those concepts;
- function contracts that make each action's inputs, outputs, and effects inspectable.

The first useful result is a validated, inspectable model and a trace showing how an agent's proposed work reaches an approval boundary. The model should be reusable by a CLI, application adapter, visual editor, or AI client without changing its semantics.

## Product boundary

- **Core:** versioned model format, concept/state/action semantics, function contracts, synchronization rules, deterministic validation, and execution traces.
- **Adapters:** programming-language bindings, application integrations, Git and CI, visual tools, and AI/MCP clients. They translate at the boundary and do not redefine core semantics.
- **Project dogfooding:** CaaF's own Git workflow may exercise the model and core. It is a development technique, not a feature users need in order to use CaaF.

## Staged path

1. **Model:** define concepts, state, actions, function signatures/effects, and `when` / `then` synchronizations in a versioned language-neutral format.
2. **Validate:** check references, input/output mappings, state transitions, and effect declarations; show errors tied to the relevant concept or connection.
3. **Explore:** execute a deterministic example event and produce a concept-level trace of actions, state changes, and emitted events. Keep function implementations behind an explicit boundary.
4. **Integrate:** add one thin adapter that binds declared functions to real code; use shared examples to prove that other language adapters preserve the same behavior.
5. **Connect tools:** build optional Git/CI, visual, and AI/MCP adapters on the stable model and engine.

## Current state

The current Rust prototype parses and validates a JSON design, previews direct `when` / `then` calls for a supplied event, and can route changed Git paths to declared review guidance. A browser explorer reads the same JSON model and visualizes its concepts, actions, state transitions, and synchronizations; a separate in-memory demo adapter can traverse the included agent-workspace flow. An experimental CLI harness traverses the same example with fixed simulated handlers and an interactive approval prompt. Neither demo calls an LLM or application code, writes files, or persists concept state, and they do not yet share an invocation protocol. Portable runtime semantics, real application bindings, and language adapters remain unimplemented. This prototype is a starting point for the model and engine; it is not the product endpoint.

The existing Git path gate can remain as a small internal dogfooding adapter while the core moves toward model validation and deterministic behavior traces.

## Design principles

- Concepts are the units of meaning and composition.
- Keep the model at the smallest level that preserves a real responsibility boundary. A concept should own meaningful behavior or invariants; a noun, field, workflow step, or helper function alone is not enough reason to create one.
- Before adding a concept, ask whether it has distinct state or invariants, owns behavior that needs an independent boundary, or makes reuse/integration meaningfully clearer. Treat these as design prompts, not a numeric checklist.
- Keep values such as `amount` and `order_id` as fields, actions such as `submit` as actions, and implementation details as functions unless they grow an independent domain responsibility.
- State, behavior, synchronization, and function contracts are explicit in the model.
- Domain coordination uses `when` / `then`; imperative control flow belongs inside an implementation function.
- Core semantics stay small, deterministic, language-neutral, and independent of AI vendors.
- AI may help author or explain a model, but it does not silently change its meaning or replace validation.
- Effects and approval boundaries are visible in the model and execution trace.
- Integrations remain optional adapters; no single tool or workflow defines CaaF.

# CaaF architecture

## Product core

CaaF is a language-neutral conceptual model and a small engine for describing and exploring composed behavior. The model names concepts, their state and actions, the function contracts behind those actions, and the `when` / `then` synchronizations that connect them.

The core owns:

- a versioned model format and stable domain semantics;
- deterministic validation of references, contracts, transitions, synchronization mappings, and declared effects;
- concept action dispatch and explicit state changes;
- execution traces that explain which concepts acted, what state changed, and which event connected the next action.

The core does not own product-specific business implementations, persistence vendors, application frameworks, Git providers, or AI-vendor behavior. Implementation functions remain behind an explicit boundary.

## Small and language-neutral

Rust is the initial reference engine. Language independence comes from the versioned JSON model, protocol rules, and shared conformance examples—not from maintaining independent implementations that slowly diverge.

Future adapters should call the same core semantics or implement the same conformance contract. Node.js and Python adapters are useful early targets, but the design must allow other languages without adding language-specific branches to the model.

## Keep concepts meaningful

Do not create a concept for every noun, field, helper, or step in a flow. A concept represents a distinct domain responsibility whose behavior or invariants deserve an explicit boundary. Keep ordinary values inside state and action contracts; keep implementation details inside functions.

Before adding a concept, ask:

- Does it own a meaningful behavior, invariant, or lifecycle?
- Does a separate boundary make the domain easier to understand, reuse, or integrate?
- Could the behavior stay clear as an action, state field, or function on an existing concept?

These questions guide judgment rather than impose a rigid checklist. For example, `Order` and `Payment` can be separate concepts when they have distinct responsibilities, while `amount` remains data mapped between their actions.

## Adapters

- **Application adapters** bind declared function contracts to implementations in a host language.
- **Persistence adapters** store concept state through an explicit interface.
- **Git and CI adapters** may connect changed code to a model. The current local path gate is an early dogfooding adapter, not the product core.
- **Visual tools** may author and inspect the same versioned model.
- **AI/MCP adapters** may help author, explain, or navigate models. They remain optional and cannot silently redefine model semantics.

Adapter transport is not frozen. Keep boundaries narrow and prove what crosses them with one real adapter and shared examples before standardizing a transport.

The proposed runtime API boundary and staged Rust/WASM implementation are recorded in [`spec/runtime-v1.md`](spec/runtime-v1.md). It remains a draft until the CLI and browser both execute through the shared core.

## Current prototype

The Rust CLI parses and validates the design model, previews a source event's direct `when` / `then` calls, offers a Git path gate for dogfooding, and delegates `run` orchestration to the exported `src/runtime.rs` library API. That core keeps concept state in memory, matches synchronizations, validates mapped events, and pauses before approved effects. The CLI supplies the simulated handler and terminal approval prompt. The browser still interprets the same handler fixture independently; moving it onto the Rust core through WASM is the next step. Neither demo calls an LLM or application code, writes files, or persists state.

## Dogfooding

CaaF may use its own model and Git workflow to exercise changes to the core. This helps test the model while it evolves. It stays an internal development practice; users do not need a Git repository or a contribution gate to use CaaF.

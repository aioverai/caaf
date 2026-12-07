# CaaF

**Concepts as a Function: a small, language-neutral engine for composed behavior and a contract gate for Git changes.**

When a contributor changes code, CaaF uses the project's concept contracts to identify affected concepts, run relevant checks, and report incompatibilities grouped by concept. It suggests a contract-aligned next step from the same composition. The goal is to catch meaningful drift early without making reviewers decode every changed line.

The maintainer still decides whether a change is accepted. Findings are evidence for review, not automatic approval or rejection of a contributor.

## First slice

- Validate the contract model itself: concepts, state, actions, function contracts, and synchronizations.
- Bind concepts and review actions to changed paths through path-filtered `when` / `then` synchronizations.
- Read a Git diff, identify affected concepts, and flag changed paths that have no concept contract.
- Return review guidance grouped by affected concept instead of generating a comment for every changed line.
- Grow from impact routing into executable contract checks and repair suggestions derived from the same concept composition.
- Keep analysis deterministic and local by default; no LLM is required for the gate.

The current prototype validates the design and routes Git diff paths to concept review actions. Language-aware code checks and automated, finding-specific repair suggestions are future slices; the current guidance is explicit declarative review advice, not an inferred diagnosis.

## Review shape

```text
Git diff
  → changed paths
  → affected concepts
  → concept review actions selected through synchronizations
  → concept-grouped impact report + declared guidance
  → maintainer review
```

The gate targets contract and behavior mismatches it can establish from declared checks. It will not claim to infer arbitrary intent or prove that all code is correct. File/line locations may be included as evidence, while the primary review unit stays the affected concept and its contract.

## Design model

- Concepts own state and observable actions.
- Each action declares a function contract it uses.
- Synchronizations connect one concept action to another and map event outputs to action inputs.
- The checker reports unknown references, incompatible contracts, invalid state transitions, and unapproved write effects.

The first version uses one JSON file and a small JSON type vocabulary (`string`, `number`, `boolean`). Conditional synchronization, persistence semantics, and code generation are out of scope for this slice.

## Language independence

The design contract is the shared boundary, not a promise to reimplement the engine in every language. Rust is the initial reference engine. Future Node.js and Python SDKs/adapters should define and invoke actions through the same versioned JSON contract and conformance examples; they must not fork synchronization or state semantics. Agent clients connect through MCP when supported, with vendor-specific adapters kept outside the core. See [`ARCHITECTURE.md`](ARCHITECTURE.md) and [`spec/design-v1.md`](spec/design-v1.md).

## Try it

```sh
cargo run -- check examples/caaf-self.json
cargo run -- gate examples/caaf-self.json --base main
```

Exit codes: `0` for a valid design, `1` for design errors, `2` for command or file errors.
The `gate` command compares `<git-ref>...HEAD`; each changed path must match a path-filtered `when` synchronization or an explicit `ignored_paths` pattern.

## Design

```text
design = concepts + functions + synchronizations
concept = state + actions
action = observable inputs/outputs + state transitions + function reference
synchronization = source action event + target action + explicit input mapping
```

## Behavioral rule

Domain behavior and concept coordination are declared in the design, using `when` / `then` synchronizations and explicit state transitions. Design authors do not encode domain branching as imperative `if` / `else` code. The Rust implementation may use conditionals internally to parse and validate declarations; that implementation detail is not part of the design language. This first slice supports event-triggered `when` / `then` links; conditional guards are not supported yet.

See [`examples/caaf-self.json`](examples/caaf-self.json) for a complete design.

## License

Licensed under the Apache License, Version 2.0. See [`LICENSE`](LICENSE).

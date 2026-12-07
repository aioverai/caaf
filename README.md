# CaaF

**Concepts as a Function: an early prototype for describing composed behavior and dogfooding a contract gate on CaaF itself.**

CaaF is currently being used to exercise its own concept contract against changes in this repository. This is dogfooding: it helps us test whether a small, explicit design can connect concepts, state, actions, functions, synchronizations, and changed file paths in a reviewable way.

Today, the Rust CLI validates the design JSON and can compare a Git diff with the paths and review guidance declared in that design. It can report which declared concepts are associated with changed paths and which paths have no declared mapping. It does **not** inspect arbitrary source code to prove behavioral compatibility, run project-specific checks, or generate diagnosis-specific fixes.

Other projects are not restricted from using CaaF by design, but the current prototype is not yet a general-purpose gate for them. A project would need its own CaaF design contract and path mappings; authoring, validating, and maintaining contracts for external repositories is a future capability we still need to build and document. The project maintainer remains responsible for deciding whether a change is accepted.

## Current prototype

- Validate a design model containing concepts, state, actions, function contracts, and synchronizations.
- Bind declared concepts and review guidance to changed paths through path-filtered `when` / `then` synchronizations.
- Compare a Git diff with those declarations and report mapped and unmapped paths.
- Keep this first gate deterministic and local; it does not require an LLM.

Executable contract checks, language-aware source analysis, general onboarding for other repositories, and finding-specific repair suggestions are future work.

## Review shape

```text
Git diff in CaaF
  → changed paths
  → declared path mappings in CaaF's design
  → concept-grouped review guidance or unmapped-path report
  → maintainer review
```

The current gate checks declared design structure and path mappings. It does not establish arbitrary source-code behavior or prove that code is correct. File/line details can help locate changes, while the review guidance is grouped by the concepts declared in the design.

## Design model

- Concepts own state and observable actions.
- Each action declares a function contract it uses.
- Synchronizations connect one concept action to another and map event outputs to action inputs.
- The checker reports unknown references, incompatible contracts, invalid state transitions, and unapproved write effects.

The first version uses one JSON file and a small JSON type vocabulary (`string`, `number`, `boolean`). Conditional synchronization, persistence semantics, and code generation are out of scope for this slice.

## Language independence

The design contract is intended to be a shared boundary across languages. Rust is the initial reference implementation. Node.js and Python adapters, shared conformance examples, and MCP support for AI clients are planned; they are not implemented capabilities of this prototype. See [`ARCHITECTURE.md`](ARCHITECTURE.md) and [`spec/design-v1.md`](spec/design-v1.md).

## Try it

```sh
cargo run -- check examples/caaf-self.json
cargo run -- gate examples/caaf-self.json --base main
```

Exit codes: `0` for a valid design, `1` for design errors, `2` for command or file errors.
The `gate` command compares `<git-ref>...HEAD` against the path mappings in the supplied design; each changed path must match a path-filtered `when` synchronization or an explicit `ignored_paths` pattern. The checked-in example is CaaF's own dogfooding contract, not a ready-made contract for another repository.

## Design

```text
design = concepts + functions + synchronizations
concept = state + actions
action = observable inputs/outputs + state transitions + function reference
synchronization = source action event + target action + explicit input mapping
```

## Behavioral rule in the design model

Domain behavior and concept coordination are declared in the design, using `when` / `then` synchronizations and explicit state transitions. Design authors do not encode domain branching as imperative `if` / `else` code. The Rust implementation may use conditionals internally to parse and validate declarations; that implementation detail is not part of the design language. This first slice supports event-triggered `when` / `then` links; conditional guards are not supported yet.

See [`examples/caaf-self.json`](examples/caaf-self.json) for CaaF's self-dogfooding design.

## License

Licensed under the Apache License, Version 2.0. See [`LICENSE`](LICENSE).


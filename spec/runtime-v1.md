# CaaF runtime protocol v1

This document defines the shared CaaF runtime boundary. The CLI and browser call the Rust engine; browser calls pass through the generated WebAssembly bridge.

## Goal

The CLI and browser must interpret a design with the same dispatch, synchronization, state, contract, and approval semantics. The Rust runtime core owns those semantics. Frontends are adapters: the CLI translates terminal input/output, and the browser calls the same core through WebAssembly. They must not contain separate orchestration loops.

The runtime does not decide what an LLM should do, implement application functions, or persist application state. A function adapter supplies outputs for a declared function contract. In the current demo, the adapter reads `examples/agent-workspace.demo.json` and produces simulated outputs.

## Runtime responsibilities

The shared core owns:

- validating the starting action and all mapped inputs and outputs against declared contracts;
- maintaining the in-memory concept state for one run;
- dispatching actions and applying declared state transitions;
- matching `when` / `then` synchronizations and mapping emitted event fields;
- enforcing a bounded step limit and failing closed on unknown actions or invalid mappings;
- stopping before a function whose effect requires approval, and resuming only after an explicit decision;
- producing a structured trace with action, state, event, synchronization, and approval records.

Adapters own presentation, input collection, handler registration, and any real-world I/O. They must not independently decide which synchronization runs or whether an effect may cross an approval boundary.

## Approval boundary

An approval request is a runtime result, not a prompt owned by a handler. Before approval, the runtime may expose the proposed action, declared effect, mapped inputs, and affected-resource summary to the adapter. It must not invoke that action's handler. An adapter returns an approval decision tied to the pending run and action. Denial ends the run without invoking the handler; approval resumes that action once.

This protocol describes an in-process approval pause. It does not provide durable approvals, identity, signatures, tamper resistance, or authorization across processes. Those require a separate security design.

## Host API shape

The first implementation should expose a typed Rust API, with a narrow JSON wrapper for WebAssembly:

```text
start(design, entry_action, inputs, handler_catalog) -> RunState
resume(run_state, approval_decision, handler_catalog) -> RunState
```

`RunState` is one of:

```text
Running { trace, pending_handler }
AwaitingApproval { trace, pending_action, effect, mapped_inputs }
Completed { trace, final_state }
Denied { trace, denied_action }
Failed { trace, error }
```

Handler outputs are returned as JSON values and checked by the core before any synchronization consumes them. Handler invocation is explicit: the core requests a function call from the host, the host returns its result, and the core continues. This keeps application code outside the language-neutral design while preserving one orchestration engine.

## Compatibility rules

- The runtime API is versioned independently from `caaf.design.v1`.
- Core behavior is deterministic for the same design, entry input, handler responses, and approval decisions.
- Trace records use stable machine-readable fields; human-readable text is adapter presentation.
- No adapter may silently auto-approve a declared approval boundary.
- Missing handlers, invalid handler outputs, unsupported effects, and step-limit exhaustion fail closed.
- Shared conformance examples must be run against every adapter before it is described as compatible.

## Implementation path

1. Extract orchestration and state handling from `src/main.rs` into the exported `src/runtime.rs` Rust library API. The initial API now returns structured invocation/approval signals and step results instead of printing or exiting.
2. Keep terminal prompting and demo fixture I/O in the CLI adapter; let it drive the library API.
3. Add the WebAssembly wrapper over that same library and replace the browser's `advanceRuntime` orchestration loop with calls to it. **Complete:** the browser adapter consumes runtime signals and returns fixture-defined handler outputs and approval decisions.
4. Define shared conformance vectors for dispatch, state transitions, mapping, approval, denial, and failure cases; use these before adding another language binding.

The current JSON demo fixture is useful handler data, but it is not itself this runtime protocol. The runtime core owns orchestration; the fixture remains an adapter-owned source of simulated handler outputs.

# CaaF architecture

## Keep the motor small

**Target core:** interpret versioned design contracts; own concept state, action dispatch, `when` / `then` synchronization, deterministic validation, and the approval boundary around declared effects. Product-specific business rules and provider SDKs stay outside the core.

**Current prototype:** validate the design contract and route changed Git paths to concept review guidance. Runtime state execution and language adapters have not been implemented yet.

Rust is the first reference engine because the current prototype is Rust. Language independence comes from the versioned JSON design format, protocol rules, and shared conformance examples—not from maintaining three independent implementations of the same semantics.

## Language and agent adapters

- **Rust engine:** reference semantics and local Git contract gate.
- **Node.js and Python SDKs:** author or implement concept functions against the shared JSON contracts; call the engine through a stable adapter protocol.
- **AI clients:** use MCP where available. Vendor-specific connectors translate at the edge and do not add vendor branches to the core.
- **Other languages:** implement the same adapter protocol and pass the same conformance examples.

The adapter transport is not frozen yet. Keep it behind a narrow interface until the first Node.js/Python adapter proves what needs to cross the boundary.

## Dogfooding

The repository's pull-request workflow runs CaaF against its own concept design. CaaF reports impacts by concept; ordinary compiler and CI checks remain independent evidence. The gate does not approve or merge contributions.

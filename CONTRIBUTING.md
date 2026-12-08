# Contributing

Thanks for helping improve CaaF. It is an early prototype, so focused feedback, examples, documentation fixes, and small implementation changes are all welcome.

## Before you start

- Open an issue for a larger feature or a change to model semantics so its scope can be discussed first.
- Keep the core language-neutral and deterministic. Integrations belong in adapters; AI may assist but must not silently redefine model meaning.
- Express domain coordination with declared `when` / `then` synchronizations and state transitions. Function implementations may use ordinary control flow internally.
- Avoid concept explosion: do not turn every noun, field, helper, or workflow step into a concept. Add a concept when it owns a distinct behavior, invariant, lifecycle, or useful integration boundary; otherwise keep it as data or behavior within an existing concept.
- When proposing a concept, explain what responsibility it owns and why an action, state field, function, or synchronization on an existing concept is not enough. There is no target concept count; prefer the smallest model that stays clear.
- Be explicit about current limits: `plan` previews a declared flow but does not invoke application functions or mutate state.

## Local checks

Install stable Rust and Cargo. Node.js is needed only when changing the browser explorer.

From the repository root, run:

```sh
cargo check --locked
cargo run --locked -- check examples/caaf-self.json
cargo run --locked -- check examples/commerce.json
cargo run --locked -- plan examples/commerce.json Order.submit --event amount=42 --event order_id=ord-001
node --check web/app.js
```

When changing the shared runtime or browser binding, also build the WASM bridge from PowerShell:

```powershell
.\scripts\build-wasm.ps1
```

The Node.js check is optional when your change does not touch `web/`. The `plan` command is a preview; it does not execute the payment function. The browser and CLI read the same `examples/agent-workspace.demo.json` fixture, and flow orchestration belongs in the shared Rust runtime.

If your checkout has the target branch locally, also check that changed paths have a CaaF dogfood route:

```sh
cargo run --locked -- gate examples/caaf-self.json --base origin/main
```

The pull request workflow runs the model gate and the relevant build, example, preview, and browser syntax checks.

## Pull requests

- Keep changes focused and explain the user-visible problem they solve.
- Update examples and model-format documentation when semantics or the JSON design shape changes.
- Include the output of relevant local checks in the pull request description.
- Do not describe the bounded demo harness as a portable runtime or claim language adapters and application-code binding before they exist.

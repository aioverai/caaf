# Maintainer note: CaaF first-use pilot

This short session checks whether a developer can understand how CaaF models an agent's proposed work and its human approval boundary. `run` exercises a bounded demo harness with fixed simulated handlers; it does not connect an LLM or change files.

## Goal

Find out whether CaaF helps a developer follow an agent task, understand what data reaches a proposed workspace change, see where human approval is required, and notice an inconsistent contract.

## Participant

Ask a developer who has not helped build CaaF. Give them the repository and let them inspect `examples/agent-workspace.json` and the README. Avoid explaining the intended answer before the tasks.

## 15-minute session

1. **Understand (2 min):** In your own words, what happens when `Task.submit` occurs? What does the agent do next?
2. **Trace the proposal (3 min):** Run `cargo run --locked -- check examples/agent-workspace.json` and `cargo run --locked -- plan examples/agent-workspace.json Task.submit --event task_id=task-42 --event instruction=prepare-release --event workspace_id=repo-1`. Point out the mapped inputs to `Agent.plan`.
3. **Try the harness (4 min):** Run `cargo run --locked -- run examples/agent-workspace.json Task.submit --input instruction=prepare-release --input workspace_id=repo-1`. Inspect the summary, affected resources, and risk at the approval prompt. Try denying once; then rerun and type `approve`. Does the output make clear that the write is simulated and no files change?
4. **Try localhost (2 min):** Open `http://127.0.0.1:4173/web/`, load **Agent workspace change**, and run the browser demo. Are the proposal and approval choices easy to understand?
5. **Change one contract (2 min):** In a temporary copy of `agent-workspace.json`, change the `proposed_changes` mapping to `$event.missing_change`. Run `check` and note whether the error explains the contract mismatch.
6. **Value (2 min):** Would this help in a project you work on? What would you expect CaaF to catch next, and what part was confusing or unnecessary?

## Message to invite a participant

> Hey! I’m working on CaaF, an open-source project exploring how an AI agent’s proposed actions can be made clear and reviewable before they affect a workspace. There’s a small example where an agent plans a change, passes its rationale, affected files, and risk to a human approval boundary, then verifies the result. Would you spend about 15 minutes exploring it and tell me what feels clear, confusing, or missing? No prep needed—I’m looking for candid feedback, not a positive review. The included `run` command uses simulated handlers: it calls no real LLM and changes no files. If you’re interested, I’ll send the repo and a few short tasks.

## Facilitator prompts

Use these prompts without teaching the model first:

- “What do you think this command will do?”
- “Can you show me where the proposed changes, affected resources, and risk go?”
- “What do you expect `requires_approval` to mean here?”
- “What would you trust this output to prove?”
- “Where did you hesitate or look for more information?”

## Capture

Record brief notes, with the participant's permission:

- Could they explain the Task → Agent → Workspace flow without coaching?
- Did they distinguish the simulated agent handler from a real LLM or application runtime?
- Did they understand the approval boundary?
- Did `check` catch the deliberately broken mapping? If not, that is a concrete validator gap.
- Was the model worth the effort of writing?
- What one capability would make them try it in their own project?

Do not treat a friendly reaction as validation. Look for a concrete use case, a confusing step, or willingness to try CaaF on a real small flow.

## Current known limitation to watch

The `check` validator should reject the deliberately missing `$event.missing_change` source output. If it accepts the model, capture that as a bug before claiming it detects the mismatch. `plan` previews one handoff at a time. `run` traverses only the built-in simulated handlers; it does not call an LLM or write files, and approval is an ephemeral terminal prompt rather than a durable authorization record.

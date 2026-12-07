# CaaF first-use pilot

This short session checks whether a developer can understand and use CaaF's current design-time model. It does not evaluate runtime execution: `plan` previews declared behavior and never invokes application functions.

## Goal

Find out whether CaaF helps a developer see a cross-concept handoff, understand its input mapping and approval boundary, and notice when the declared contract is inconsistent.

## Participant

Ask a developer who has not helped build CaaF. Give them the repository and let them inspect `examples/commerce.json` and the README. Avoid explaining the intended answer before the tasks.

## 15-minute session

1. **Understand (3 min):** In your own words, what happens when `Order.submit` occurs? What does CaaF check here?
2. **Trace (4 min):** Run the documented `check` and `plan` commands. Point out the event values, target action, and where approval is required.
3. **Find the boundary (2 min):** Does this run a payment function or change application state? What evidence in the output tells you?
4. **Change one contract (4 min):** In a temporary copy of `commerce.json`, change the `order_id` mapping to `$event.missing_id`. Run `check` and `plan`. Note whether the result is clear and whether it catches the missing source field.
5. **Value (2 min):** Would this help in a project you work on? What would you expect CaaF to catch next, and what part was confusing or unnecessary?

## Message to invite a participant

> Hey! I’m testing an early open-source project called CaaF. It models how domain actions connect and checks whether their declared contracts line up. Could you spend about 15 minutes trying a tiny Commerce example and tell me what is clear, confusing, or missing? No prep needed, and I’m interested in honest feedback rather than a positive review. It currently previews a flow; it does not run application code. If you’re up for it, I’ll send the repo and a few short tasks.

## Facilitator prompts

Use these prompts without teaching the model first:

- “What do you think this command will do?”
- “Can you show me where the payment inputs come from?”
- “What do you expect `requires_approval` to mean here?”
- “What would you trust this output to prove?”
- “Where did you hesitate or look for more information?”

## Capture

Record brief notes, with the participant's permission:

- Could they explain the flow without coaching?
- Did they distinguish preview from execution?
- Did they understand the approval boundary?
- Did `check` catch the deliberately broken mapping? If not, that is a concrete validator gap.
- Was the model worth the effort of writing?
- What one capability would make them try it in their own project?

Do not treat a friendly reaction as validation. Look for a concrete use case, a confusing step, or willingness to try CaaF on a real small flow.

## Current known limitation to watch

The current `check` validator is intended to validate synchronization mappings, but the CLI implementation should be observed against the deliberately missing `$event.missing_id` mapping. If it accepts the model, capture that as a bug to fix before presenting the check as detecting that case. The `plan` preview may omit unresolved mapping values, so inspect both outputs.

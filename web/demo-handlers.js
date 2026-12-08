window.CaafDemoHandlers = Object.freeze({
  'task.submit': ({ instruction, workspace_id }) => ({
    task_id: 'task-browser-demo-001',
    instruction,
    workspace_id
  }),
  'agent.plan': ({ task_id, instruction, workspace_id }) => ({
    task_id,
    workspace_id,
    plan_id: 'plan-browser-demo-001',
    summary: `Plan for: ${instruction}`,
    affected_resources: 'README.md',
    proposed_changes: 'Demonstration change: review README.md.',
    risk: 'low (simulated demo)'
  }),
  'workspace.apply': ({ task_id, workspace_id }) => ({
    task_id,
    workspace_id,
    change_id: 'change-browser-demo-001'
  }),
  'agent.verify': ({ task_id }) => ({
    task_id,
    verification_result: 'passed (simulated browser demo)'
  }),
  'task.complete': () => ({ status: 'complete (simulated browser demo)' })
});

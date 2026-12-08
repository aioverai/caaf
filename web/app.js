import initRuntime, { WasmSession } from './pkg/caaf.js';

const runtimeReady = initRuntime();
const byId = (id) => document.getElementById(id);
const state = { design: null, demo: null, selectedConcept: null, selectedAction: null, toastTimer: null, runtimeEntry: null, runtimeRun: null };
const SVG_NS = 'http://www.w3.org/2000/svg';
const LANE_WIDTH = 300;
const NODE_WIDTH = 225;
const NODE_HEIGHT = 103;
const ROW_HEIGHT = 158;
const TOP_OFFSET = 76;

function endpointKey(concept, action) { return `${concept}\u0000${action}`; }
function element(tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

function isRecord(value) { return value !== null && typeof value === 'object' && !Array.isArray(value); }

function inspectShape(design) {
  const errors = [];
  if (!isRecord(design)) return ['The JSON root must be an object.'];
  if (design.schema !== 'caaf.design.v1') errors.push('Unsupported or missing schema (expected caaf.design.v1).');
  if (typeof design.id !== 'string' || !design.id.trim()) errors.push('The model needs a non-empty id.');
  if (!Array.isArray(design.concepts)) errors.push('The model needs a concepts array.');
  if (!Array.isArray(design.functions)) errors.push('The model needs a functions array.');
  if (!Array.isArray(design.synchronizations)) errors.push('The model needs a synchronizations array.');
  if (Array.isArray(design.concepts)) {
    design.concepts.forEach((concept, index) => {
      if (!isRecord(concept) || typeof concept.id !== 'string' || !Array.isArray(concept.actions)) {
        errors.push(`Concept at index ${index} needs an id and actions array.`);
        return;
      }
      concept.actions.forEach((action, actionIndex) => {
        if (!isRecord(action) || typeof action.id !== 'string' || typeof action.uses !== 'string') {
          errors.push(`Action at concepts[${index}].actions[${actionIndex}] needs an id and function reference.`);
        }
      });
    });
  }
  if (Array.isArray(design.functions) && design.functions.some(fn => !isRecord(fn) || typeof fn.id !== 'string')) {
    errors.push('Each function needs an id.');
  }
  if (Array.isArray(design.synchronizations) && design.synchronizations.some(sync =>
    !isRecord(sync) || typeof sync.id !== 'string' || !isRecord(sync.when) || !isRecord(sync.then)
      || typeof sync.when.concept !== 'string' || typeof sync.when.action !== 'string'
      || typeof sync.then.concept !== 'string' || typeof sync.then.action !== 'string')) {
    errors.push('Each synchronization needs an id and complete when/then endpoints.');
  }
  return errors;
}

function announce(message) {
  const toast = byId('toast');
  toast.textContent = message;
  toast.classList.add('visible');
  clearTimeout(state.toastTimer);
  state.toastTimer = setTimeout(() => toast.classList.remove('visible'), 2700);
}

function setModel(design, label, demo = null) {
  const errors = inspectShape(design);
  if (errors.length) {
    announce(errors[0]);
    setStatus(`Could not load model · ${errors[0]}`, true);
    return false;
  }
  state.design = design;
  state.demo = demo;
  state.runtimeEntry = null;
  state.runtimeRun = null;
  state.selectedConcept = design.concepts[0]?.id ?? null;
  state.selectedAction = design.concepts[0]?.actions?.[0]?.id ?? null;
  byId('model-summary').classList.remove('empty-summary');
  byId('model-summary').querySelector('strong').textContent = design.id;
  byId('model-summary').querySelector('small').textContent = label;
  const concepts = design.concepts.length;
  const actions = design.concepts.reduce((sum, concept) => sum + (concept.actions?.length ?? 0), 0);
  byId('concept-count').textContent = concepts;
  byId('stat-concepts').textContent = concepts;
  byId('stat-actions').textContent = actions;
  byId('stat-syncs').textContent = design.synchronizations.length;
  setStatus('Model loaded · run `cargo check` for full contract validation');
  render();
  return true;
}

function setStatus(message, invalid = false) {
  const status = byId('model-status');
  status.classList.toggle('invalid', invalid);
  status.innerHTML = '';
  const dot = element('span', 'status-dot');
  status.append(dot, element('span', '', message));
}

function selectedAction() {
  if (!state.design || !state.selectedConcept || !state.selectedAction) return null;
  const concept = state.design.concepts.find(item => item.id === state.selectedConcept);
  const action = concept?.actions?.find(item => item.id === state.selectedAction);
  return action ? { concept, action } : null;
}

function render() {
  renderNavigation();
  renderGraph();
  renderDetails();
}

function renderNavigation() {
  const nav = byId('concept-nav');
  nav.replaceChildren();
  if (!state.design) return;
  for (const concept of state.design.concepts) {
    const button = element('button', `concept-button${concept.id === state.selectedConcept ? ' active' : ''}`);
    button.type = 'button';
    button.setAttribute('aria-current', concept.id === state.selectedConcept ? 'true' : 'false');
    button.append(element('span', 'concept-glyph', '◇'), element('span', 'concept-name', concept.id), element('span', 'concept-action-count', String(concept.actions?.length ?? 0)));
    button.addEventListener('click', () => {
      state.selectedConcept = concept.id;
      state.selectedAction = concept.actions?.[0]?.id ?? null;
      render();
    });
    nav.append(button);
  }
}

function renderGraph() {
  const canvas = byId('model-canvas');
  const empty = byId('empty-state');
  const svg = byId('connections');
  const nodes = byId('graph-nodes');
  if (!state.design) {
    canvas.hidden = true;
    empty.hidden = false;
    return;
  }

  empty.hidden = true;
  canvas.hidden = false;
  nodes.replaceChildren();
  svg.replaceChildren();

  const lanes = state.design.concepts.map((concept, laneIndex) => {
    const lane = element('section', 'concept-lane');
    lane.style.left = `${laneIndex * LANE_WIDTH + 18}px`;
    const title = element('div', 'lane-title');
    title.append(document.createTextNode(concept.id), element('span', 'lane-count', `${concept.actions?.length ?? 0} actions`));
    lane.append(title);

    (concept.actions ?? []).forEach((action, actionIndex) => {
      const fn = state.design.functions.find(item => item.id === action.uses);
      const card = element('button', `action-node${concept.id === state.selectedConcept && action.id === state.selectedAction ? ' selected' : ''}`);
      card.type = 'button';
      card.style.left = '0px';
      card.style.top = `${TOP_OFFSET + actionIndex * ROW_HEIGHT}px`;
      card.setAttribute('aria-label', `${concept.id}.${action.id}, ${fn?.effect ?? 'unknown'} effect`);
      card.append(element('div', 'node-topline'));
      card.firstChild.append(element('span', 'node-action', action.id), element('span', `node-effect${fn?.effect === 'write' ? ' write' : ''}`, fn?.requires_approval ? 'approval' : (fn?.effect ?? 'function')));
      card.append(element('div', 'node-function', action.uses));
      card.append(element('div', 'node-divider'));
      const contracts = element('div', 'node-contract');
      contracts.append(element('span', '', `in ${Object.keys(action.inputs ?? {}).length}`), element('span', '', `out ${Object.keys(action.outputs ?? {}).length}`));
      card.append(contracts);
      const transition = action.transitions?.[0];
      if (transition) card.append(element('div', 'node-transition', `${transition.state}: ${transition.from} → ${transition.to}`));
      card.addEventListener('click', () => {
        state.selectedConcept = concept.id;
        state.selectedAction = action.id;
        render();
      });
      lane.append(card);
    });
    nodes.append(lane);
    return { concept, laneIndex };
  });

  const maxActions = Math.max(1, ...state.design.concepts.map(concept => concept.actions?.length ?? 0));
  const width = Math.max(byId('graph-scroll').clientWidth, state.design.concepts.length * LANE_WIDTH + 30);
  const height = Math.max(byId('graph-scroll').clientHeight, TOP_OFFSET + maxActions * ROW_HEIGHT + 30);
  canvas.style.width = `${width}px`;
  canvas.style.height = `${height}px`;
  svg.setAttribute('viewBox', `0 0 ${width} ${height}`);
  svg.setAttribute('width', String(width));
  svg.setAttribute('height', String(height));

  const endpointCenters = new Map();
  for (const concept of state.design.concepts) {
    const laneIndex = lanes.find(item => item.concept.id === concept.id).laneIndex;
    (concept.actions ?? []).forEach((action, actionIndex) => {
      endpointCenters.set(endpointKey(concept.id, action.id), {
        x: laneIndex * LANE_WIDTH + 18 + NODE_WIDTH / 2,
        y: TOP_OFFSET + actionIndex * ROW_HEIGHT + NODE_HEIGHT / 2
      });
    });
  }

  for (const sync of state.design.synchronizations) {
    const from = endpointCenters.get(endpointKey(sync.when.concept, sync.when.action));
    const to = endpointCenters.get(endpointKey(sync.then.concept, sync.then.action));
    if (!from || !to) continue;
    const path = document.createElementNS(SVG_NS, 'path');
    const direction = to.x >= from.x ? 1 : -1;
    const bend = Math.max(36, Math.abs(to.x - from.x) * 0.42);
    const d = `M ${from.x + direction * NODE_WIDTH * 0.42} ${from.y} C ${from.x + direction * bend} ${from.y}, ${to.x - direction * bend} ${to.y}, ${to.x - direction * NODE_WIDTH * 0.42} ${to.y}`;
    path.setAttribute('d', d);
    path.setAttribute('class', 'sync-path');
    svg.append(path);
  }
}

function renderDetails() {
  const selected = selectedAction();
  const panel = byId('details-panel');
  const title = byId('selected-title');
  renderRuntimeDemo();
  if (!selected) {
    title.textContent = 'Select a concept action';
    panel.hidden = true;
    return;
  }
  panel.hidden = false;
  const { concept, action } = selected;
  title.textContent = `${concept.id}.${action.id}`;
  const fn = state.design.functions.find(item => item.id === action.uses);
  const effect = fn?.effect ?? 'unknown';
  const badge = byId('effect-badge');
  badge.textContent = fn?.requires_approval ? `${effect} · approval required` : `${effect} effect`;
  badge.classList.toggle('write', effect === 'write');
  renderFields(byId('selected-inputs'), action.inputs);
  renderFields(byId('selected-outputs'), action.outputs);
  renderPreviewFields(action.outputs);

  const transitionBox = byId('selected-transitions');
  transitionBox.replaceChildren();
  const transitions = action.transitions ?? [];
  if (!transitions.length) transitionBox.append(element('span', 'no-fields', 'No declared transition'));
  for (const transition of transitions) {
    transitionBox.append(element('span', 'transition-item', `${transition.state}: ${transition.from} → ${transition.to}`));
  }

  const connectionList = byId('selected-syncs');
  connectionList.replaceChildren();
  const syncs = state.design.synchronizations.filter(sync =>
    (sync.when.concept === concept.id && sync.when.action === action.id)
      || (sync.then.concept === concept.id && sync.then.action === action.id));
  if (!syncs.length) connectionList.append(element('span', 'no-fields', 'No declared connections'));
  for (const sync of syncs) {
    const row = element('div', 'sync-item');
    row.append(element('code', '', `when ${sync.when.concept}.${sync.when.action}`), element('span', 'sync-arrow', 'then'));
    const target = element('button', 'sync-target', `${sync.then.concept}.${sync.then.action}`);
    target.type = 'button';
    target.addEventListener('click', () => selectEndpoint(sync.then.concept, sync.then.action));
    row.append(target);
    if (sync.then.with && Object.keys(sync.then.with).length) {
      const mappings = Object.entries(sync.then.with).map(([key, value]) => `${key} ← ${value}`).join(', ');
      row.append(element('span', 'sync-id', mappings));
    }
    row.append(element('span', 'sync-id', sync.id));
    connectionList.append(row);
  }
}
function renderFields(container, fields = {}) {
  container.replaceChildren();
  const entries = Object.entries(fields ?? {});
  if (!entries.length) { container.append(element('span', 'no-fields', 'No fields')); return; }
  for (const [name, type] of entries) {
    const chip = element('span', 'field-chip');
    chip.append(document.createTextNode(name), element('em', '', type));
    container.append(chip);
  }
}

function renderPreviewFields(outputs = {}) {
  const container = byId('preview-fields');
  const results = byId('preview-results');
  container.replaceChildren();
  results.replaceChildren(element('span', 'no-fields', 'Preview follows the model’s when / then declarations.'));
  for (const [name, type] of Object.entries(outputs ?? {})) {
    const label = element('label', 'preview-field', name);
    let input;
    if (type === 'boolean') {
      input = document.createElement('select');
      for (const value of ['true', 'false']) input.append(element('option', '', value));
    } else {
      input = document.createElement('input');
      input.type = type === 'number' || type === 'integer' ? 'number' : 'text';
      if (input.type === 'number') input.step = type === 'integer' ? '1' : 'any';
      input.placeholder = type === 'number' || type === 'integer' ? '42' : 'example';
    }
    input.name = name;
    input.required = true;
    label.append(input);
    container.append(label);
  }
  if (!Object.keys(outputs ?? {}).length) container.append(element('span', 'no-fields', 'This action declares no event outputs.'));
}

function runtimeAction(endpoint) {
  const [conceptId, actionId] = (endpoint ?? '').split('.');
  const concept = state.design?.concepts.find(item => item.id === conceptId);
  const action = concept?.actions?.find(item => item.id === actionId);
  return action ? { concept, action } : null;
}

function demoHandlerFor(functionId) {
  const handlers = state.demo?.handlers ?? {};
  return Object.prototype.hasOwnProperty.call(handlers, functionId) ? handlers[functionId] : null;
}

function renderRuntimeDemo() {
  const panel = byId('runtime-demo');
  const entry = byId('runtime-entry');
  const available = (state.design?.concepts ?? []).flatMap(concept =>
    (concept.actions ?? []).filter(action => isRecord(demoHandlerFor(action.uses)) && isRecord(demoHandlerFor(action.uses).outputs))
      .map(action => ({ endpoint: `${concept.id}.${action.id}`, action })));
  panel.hidden = !available.length;
  entry.replaceChildren();
  if (!available.length) return;

  const selected = available.find(item => item.endpoint === state.runtimeEntry) ?? available[0];
  state.runtimeEntry = selected.endpoint;
  for (const item of available) {
    const option = element('option', '', item.endpoint);
    option.value = item.endpoint;
    option.selected = item.endpoint === selected.endpoint;
    entry.append(option);
  }
  const fixtureEntry = state.demo?.entry;
  const defaults = fixtureEntry && `${fixtureEntry.concept}.${fixtureEntry.action}` === selected.endpoint ? fixtureEntry.inputs : {};
  renderRuntimeInputs(selected.action.inputs ?? {}, defaults);
}

function renderRuntimeInputs(inputs = {}, defaults = {}) {
  const container = byId('runtime-input-fields');
  container.replaceChildren();
  for (const [name, type] of Object.entries(inputs)) {
    const label = element('label', 'preview-field', name);
    let input;
    if (type === 'boolean') {
      input = document.createElement('select');
      for (const value of ['true', 'false']) input.append(element('option', '', value));
    } else {
      input = document.createElement('input');
      input.type = type === 'number' ? 'number' : 'text';
      if (input.type === 'number') input.step = 'any';
      input.placeholder = type === 'number' ? '42' : 'example';
    }
    input.name = name;
    if (Object.prototype.hasOwnProperty.call(defaults, name)) input.value = String(defaults[name]);
    input.required = true;
    label.append(input);
    container.append(label);
  }
  if (!Object.keys(inputs).length) container.append(element('span', 'no-fields', 'This action has no inputs.'));
}

function expandDemoValue(value, inputs) {
  if (typeof value === 'string') return value.replace(/\{\{input\.([^}]+)\}\}/g, (match, name) => {
    if (!Object.prototype.hasOwnProperty.call(inputs, name)) throw new Error(`Missing input '${name}'`);
    return typeof inputs[name] === 'string' ? inputs[name] : JSON.stringify(inputs[name]);
  });
  if (Array.isArray(value)) return value.map(item => expandDemoValue(item, inputs));
  if (isRecord(value)) return Object.fromEntries(Object.entries(value).map(([key, item]) => [key, expandDemoValue(item, inputs)]));
  return value;
}

function collectRuntimeInputs(form, contract = {}) {
  const values = {};
  for (const [name, type] of Object.entries(contract)) {
    const field = form.elements.namedItem(name);
    if (!field) continue;
    if (type === 'boolean') values[name] = field.value === 'true';
    else if (type === 'number') values[name] = Number(field.value);
    else values[name] = field.value;
  }
  return values;
}

function appendRuntimeLine(run, label, detail, className = '') {
  const row = element('div', `runtime-line${className ? ` ${className}` : ''}`);
  row.append(element('strong', '', label), element('span', '', detail));
  run.container.append(row);
}

function stopRuntime(run, message) {
  run.status = 'stopped';
  run.queue = [];
  run.pending = null;
  appendRuntimeLine(run, 'STOP', message, 'stopped');
}

function renderRuntimeApproval(run, item, action, fn) {
  const gate = element('section', 'runtime-gate');
  gate.append(element('div', 'eyebrow', 'VALVE CLOSED · HUMAN REVIEW'));
  gate.append(element('h4', '', `${item.concept}.${item.action} · ${fn.effect} effect`));
  for (const field of ['summary', 'affected_resources', 'risk', 'proposed_changes']) {
    if (item.inputs[field] !== undefined) {
      const row = element('div', 'runtime-gate-field');
      row.append(element('strong', '', field), element('span', '', String(item.inputs[field])));
      gate.append(row);
    }
  }
  gate.append(element('pre', 'runtime-payload', JSON.stringify(item.inputs, null, 2)));
  gate.append(element('p', 'runtime-disclaimer', 'This demo handler is simulated. Approving it will not modify files or call an external service.'));
  const actions = element('div', 'runtime-actions');
  const deny = element('button', 'button button-secondary', 'Deny and stop');
  deny.type = 'button';
  deny.addEventListener('click', () => {
    try { run.status = 'running'; run.session.decide(false); advanceRuntime(run); }
    catch (error) { stopRuntime(run, error.message); }
    gate.remove();
  });
  const approve = element('button', 'button button-primary', 'Approve simulated step');
  approve.type = 'button';
  approve.addEventListener('click', () => {
    gate.remove();
    appendRuntimeLine(run, 'APPROVED', 'Opening the valve for this action only.', 'approved');
    try { run.status = 'running'; run.session.decide(true); advanceRuntime(run); }
    catch (error) { stopRuntime(run, error.message); }
  });
  actions.append(deny, approve);
  gate.append(actions);
  run.container.append(gate);
  run.pending = { ...item };
  run.status = 'approval';
  gate.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
}

function advanceRuntime(run) {
  if (run.status !== 'running') return;
  let signal;
  try { signal = JSON.parse(run.session.next_json()); }
  catch (error) { return stopRuntime(run, error.message); }
  if (signal.AwaitingApproval) {
    const pending = signal.AwaitingApproval;
    run.status = 'approval';
    appendRuntimeLine(run, `STEP ${pending.step}`, `${pending.concept}.${pending.action} via ${pending.via} · ${pending.effect}`);
    renderRuntimeApproval(run, pending, null, { effect: pending.effect });
    return;
  }
  if (signal.Invoke) {
    const invocation = signal.Invoke;
    appendRuntimeLine(run, `STEP ${invocation.step}`, `${invocation.concept}.${invocation.action} via ${invocation.via} · ${invocation.effect}`);
    const handler = demoHandlerFor(invocation.function);
    if (!isRecord(handler) || !isRecord(handler.outputs)) return stopRuntime(run, `No demo handler is registered for ${invocation.function}.`);
    try {
      const outputs = Object.fromEntries(Object.entries(handler.outputs).map(([name, value]) => [name, expandDemoValue(value, invocation.inputs)]));
      const result = JSON.parse(run.session.complete_json(JSON.stringify(outputs)));
      if (handler.notice) appendRuntimeLine(run, 'DEMO', handler.notice);
      for (const transition of result.transitions) appendRuntimeLine(run, 'STATE', `${transition.concept}.${result.invocation.action} ${transition.state}: ${transition.from} → ${transition.to}`);
      appendRuntimeLine(run, 'EVENT', `${result.invocation.concept}.${result.invocation.action} ${JSON.stringify(result.outputs)}`);
      for (const syncId of result.handoffs) {
        const sync = run.design.synchronizations.find(item => item.id === syncId);
        if (sync) appendRuntimeLine(run, 'PIPE', `${sync.id} → ${sync.then.concept}.${sync.then.action}`);
      }
      advanceRuntime(run);
    } catch (error) { stopRuntime(run, `Runtime step failed: ${error.message}`); }
    return;
  }
  if (signal.Denied) {
    run.status = 'denied';
    appendRuntimeLine(run, 'DENIED', `Effect handler was not invoked for ${signal.Denied.concept}.${signal.Denied.action}; flow stopped.`, 'stopped');
    return;
  }
  if (signal.Completed) {
    run.status = 'complete';
    appendRuntimeLine(run, 'COMPLETE', 'In-memory demo finished; no files or services changed.', 'approved');
    return;
  }
  stopRuntime(run, 'The shared runtime returned an unknown signal.');
}

async function startRuntime(event) {
  event.preventDefault();
  if (!state.design) return;
  const endpoint = byId('runtime-entry').value;
  const selected = runtimeAction(endpoint);
  if (!selected) return;
  const inputs = collectRuntimeInputs(event.currentTarget, selected.action.inputs);
  await runtimeReady;
  const trace = byId('runtime-trace');
  trace.replaceChildren();
  const run = {
    design: state.design,
    container: trace,
    session: new WasmSession(JSON.stringify(state.design), selected.concept.id, selected.action.id, JSON.stringify(inputs)),
    status: 'running'
  };
  state.runtimeRun = run;
  appendRuntimeLine(run, 'HARNESS', `${state.design.id} · simulated handlers only`);
  advanceRuntime(run);
}

function previewEventFlow(event) {
  event.preventDefault();
  const selected = selectedAction();
  if (!selected) return;
  const { concept, action } = selected;
  const values = {};
  for (const [name, type] of Object.entries(action.outputs ?? {})) {
    const field = event.currentTarget.elements.namedItem(name);
    if (!field) continue;
    if (type === 'boolean') values[name] = field.value === 'true';
    else if (type === 'number' || type === 'integer') values[name] = Number(field.value);
    else values[name] = field.value;
  }

  const results = byId('preview-results');
  results.replaceChildren();
  results.append(element('div', 'preview-source', `when ${concept.id}.${action.id} emits ${JSON.stringify(values)}`));
  const syncs = state.design.synchronizations.filter(sync =>
    sync.when.concept === concept.id && sync.when.action === action.id);
  if (!syncs.length) {
    results.append(element('span', 'no-fields', 'No matching when / then synchronization is declared.'));
    return;
  }

  for (const sync of syncs) {
    const row = element('div', 'preview-result');
    row.append(element('code', '', `then ${sync.then.concept}.${sync.then.action}`));
    const mappings = sync.then.with ?? {};
    for (const [targetName, expression] of Object.entries(mappings)) {
      let value = expression;
      if (typeof expression === 'string' && expression.startsWith('$event.')) {
        value = values[expression.slice('$event.'.length)] ?? '(missing event value)';
      }
      row.append(element('span', 'mapped-value', `${targetName} = ${String(value)}`));
    }
    const targetConcept = state.design.concepts.find(item => item.id === sync.then.concept);
    const targetAction = targetConcept?.actions?.find(item => item.id === sync.then.action);
    const targetFunction = state.design.functions.find(item => item.id === targetAction?.uses);
    if (targetFunction?.requires_approval) row.append(element('span', 'preview-boundary', 'approval required before write'));
    for (const transition of targetAction?.transitions ?? []) {
      row.append(element('span', 'preview-source', `${transition.state}: ${transition.from} → ${transition.to}`));
    }
    results.append(row);
  }
}

function selectEndpoint(conceptId, actionId) {
  state.selectedConcept = conceptId;
  state.selectedAction = actionId;
  render();
  focusSelectedNode();
}

function focusSelectedNode() {
  const node = [...document.querySelectorAll('.action-node')].find(item =>
    item.getAttribute('aria-label')?.startsWith(`${state.selectedConcept}.${state.selectedAction},`));
  node?.scrollIntoView({ block: 'nearest', inline: 'nearest', behavior: 'smooth' });
}

async function loadExample(name) {
  const filenames = { 'agent-workspace': 'agent-workspace.json', commerce: 'commerce.json', 'caaf-self': 'caaf-self.json' };
  try {
    const response = await fetch(`/examples/${filenames[name]}`);
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
    const design = await response.json();
    let demo = null;
    if (name === 'agent-workspace') {
      const demoResponse = await fetch('/examples/agent-workspace.demo.json');
      if (!demoResponse.ok) throw new Error(`HTTP ${demoResponse.status} loading demo handler fixture`);
      demo = await demoResponse.json();
    }
    setModel(design, `examples/${filenames[name]}`, demo);
  } catch (error) {
    announce('Could not load the example. Start the local server from the repository root.');
    setStatus(`Example unavailable · ${error.message}`, true);
  }
}

byId('example-select').addEventListener('change', event => loadExample(event.target.value));
byId('preview-form').addEventListener('submit', previewEventFlow);
byId('runtime-form').addEventListener('submit', startRuntime);
byId('runtime-entry').addEventListener('change', event => {
  state.runtimeEntry = event.target.value;
  const selected = runtimeAction(state.runtimeEntry);
  const fixtureEntry = state.demo?.entry;
  const defaults = fixtureEntry && `${fixtureEntry.concept}.${fixtureEntry.action}` === event.target.value ? fixtureEntry.inputs : {};
  renderRuntimeInputs(selected?.action.inputs ?? {}, defaults);
});
byId('load-first-example').addEventListener('click', () => {
  byId('example-select').value = 'agent-workspace';
  loadExample('agent-workspace');
});
byId('model-file').addEventListener('change', async event => {
  const file = event.target.files?.[0];
  if (!file) return;
  try {
    const design = JSON.parse(await file.text());
    if (setModel(design, file.name)) announce(`Loaded ${file.name}`);
  } catch (error) {
    announce(`Could not read JSON: ${error.message}`);
    setStatus(`Invalid JSON · ${error.message}`, true);
  }
  event.target.value = '';
});

window.addEventListener('resize', () => { if (state.design) renderGraph(); });
setStatus('Load an example or import a model');

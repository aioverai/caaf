const byId = (id) => document.getElementById(id);
const state = { design: null, selectedConcept: null, selectedAction: null, toastTimer: null };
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

function setModel(design, label) {
  const errors = inspectShape(design);
  if (errors.length) {
    announce(errors[0]);
    setStatus(`Could not load model · ${errors[0]}`, true);
    return false;
  }
  state.design = design;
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
      …1726 tokens truncated…ct} · approval required` : `${effect} effect`;
  badge.classList.toggle('write', effect === 'write');
  renderFields(byId('selected-inputs'), action.inputs);
  renderFields(byId('selected-outputs'), action.outputs);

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
  const filenames = { commerce: 'commerce.json', 'caaf-self': 'caaf-self.json' };
  try {
    const response = await fetch(`/examples/${filenames[name]}`);
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
    const design = await response.json();
    setModel(design, `examples/${filenames[name]}`);
  } catch (error) {
    announce('Could not load the example. Start the local server from the repository root.');
    setStatus(`Example unavailable · ${error.message}`, true);
  }
}

byId('example-select').addEventListener('change', event => loadExample(event.target.value));
byId('load-first-example').addEventListener('click', () => {
  byId('example-select').value = 'commerce';
  loadExample('commerce');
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

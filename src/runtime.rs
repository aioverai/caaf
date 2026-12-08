//! Deterministic CaaF flow engine. Hosts provide function results and approval decisions.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, VecDeque};

pub type Data = BTreeMap<String, Value>;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Invocation {
    pub concept: String,
    pub action: String,
    pub function: String,
    pub effect: String,
    pub requires_approval: bool,
    pub inputs: Data,
    pub via: String,
    pub step: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Signal {
    AwaitingApproval(Invocation),
    Invoke(Invocation),
    Completed { final_state: BTreeMap<String, String> },
    Denied(Invocation),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StepResult {
    pub invocation: Invocation,
    pub outputs: Data,
    pub transitions: Vec<StateChange>,
    pub handoffs: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StateChange {
    pub concept: String,
    pub state: String,
    pub from: String,
    pub to: String,
}

#[derive(Clone, Debug)]
struct QueuedAction { concept: String, action: String, inputs: Data, via: String }

/// A single in-memory execution. It has no I/O and cannot invoke application code.
pub struct Session {
    design: Value,
    state: BTreeMap<String, String>,
    queue: VecDeque<QueuedAction>,
    pending: Option<Invocation>,
    approval_granted: bool,
    denied: Option<Invocation>,
    steps: usize,
    finished: bool,
}

impl Session {
    pub fn start(design: Value, concept: &str, action: &str, inputs: Data) -> Result<Self, String> {
        if design.get("schema").and_then(Value::as_str) != Some("caaf.design.v1") {
            return Err("unsupported design schema".into());
        }
        let endpoint = find_action(&design, concept, action).ok_or_else(|| format!("unknown action '{concept}.{action}'"))?;
        validate_values("entry input", endpoint.get("inputs"), &inputs)?;
        let mut state = BTreeMap::new();
        for c in design.get("concepts").and_then(Value::as_array).into_iter().flatten() {
            let cid = c.get("id").and_then(Value::as_str).unwrap_or_default();
            if let Some(fields) = c.get("state").and_then(Value::as_object) {
                for (name, field) in fields {
                    if let Some(initial) = field.get("initial").and_then(Value::as_str) {
                        state.insert(format!("{cid}.{name}"), initial.to_string());
                    }
                }
            }
        }
        Ok(Self { design, state, queue: VecDeque::from([QueuedAction { concept: concept.into(), action: action.into(), inputs, via: "entry".into() }]), pending: None, approval_granted: false, denied: None, steps: 0, finished: false })
    }

    /// Ask the core what the host must do next. Approval always precedes a protected invocation.
    pub fn next(&mut self) -> Result<Signal, String> {
        if let Some(denied) = self.denied.take() { return Ok(Signal::Denied(denied)); }
        if self.finished { return Ok(Signal::Completed { final_state: self.state.clone() }); }
        if let Some(invocation) = &self.pending {
            if invocation.requires_approval && !self.approval_granted { return Ok(Signal::AwaitingApproval(invocation.clone())); }
            return Ok(Signal::Invoke(invocation.clone()));
        }
        let Some(queued) = self.queue.pop_front() else { self.finished = true; return Ok(Signal::Completed { final_state: self.state.clone() }); };
        self.steps += 1;
        if self.steps > 32 { self.finished = true; return Err("step limit reached; possible synchronization cycle".into()); }
        let action = find_action(&self.design, &queued.concept, &queued.action).ok_or_else(|| format!("unknown target action '{}.{}'", queued.concept, queued.action))?;
        validate_values(&format!("{}.{} input", queued.concept, queued.action), action.get("inputs"), &queued.inputs)?;
        let transitions = action.get("transitions").and_then(Value::as_array).cloned().unwrap_or_default();
        for transition in &transitions {
            let state_name = transition.get("state").and_then(Value::as_str).unwrap_or_default();
            let expected = transition.get("from").and_then(Value::as_str).unwrap_or_default();
            let current = self.state.get(&format!("{}.{}", queued.concept, state_name)).map(String::as_str).unwrap_or("");
            if current != expected { return Err(format!("{}.{} requires {}={}, current state is '{}'", queued.concept, queued.action, state_name, expected, current)); }
        }
        let function_id = action.get("uses").and_then(Value::as_str).ok_or_else(|| "action has no function reference".to_string())?;
        let function = find_function(&self.design, function_id).ok_or_else(|| format!("unknown function '{function_id}'"))?;
        if action.get("inputs") != function.get("inputs") || action.get("outputs") != function.get("outputs") {
            return Err(format!("action '{}.{}' contract does not match function '{function_id}'", queued.concept, queued.action));
        }
        let effect = function.get("effect").and_then(Value::as_str).unwrap_or("none").to_string();
        if !["none", "read", "write"].contains(&effect.as_str()) { return Err(format!("unsupported effect '{effect}'")); }
        let requires_approval = function.get("requires_approval").and_then(Value::as_bool).unwrap_or(false);
        if effect == "write" && !requires_approval { return Err(format!("write function '{function_id}' does not require approval")); }
        let invocation = Invocation { concept: queued.concept, action: queued.action, function: function_id.into(), effect, requires_approval, inputs: queued.inputs, via: queued.via, step: self.steps };
        self.pending = Some(invocation.clone());
        self.approval_granted = false;
        if invocation.requires_approval { Ok(Signal::AwaitingApproval(invocation)) } else { Ok(Signal::Invoke(invocation)) }
    }

    pub fn decide(&mut self, approved: bool) -> Result<(), String> {
        let invocation = self.pending.as_ref().ok_or_else(|| "there is no pending invocation".to_string())?;
        if !invocation.requires_approval { return Err("the pending invocation does not require approval".into()); }
        if !approved { self.finished = true; self.denied = self.pending.take(); return Ok(()); }
        self.approval_granted = true;
        Ok(())
    }

    pub fn complete(&mut self, outputs: Data) -> Result<StepResult, String> {
        let invocation = self.pending.take().ok_or_else(|| "there is no pending handler invocation".to_string())?;
        if invocation.requires_approval && !self.approval_granted { self.pending = Some(invocation); return Err("approval is required before invoking this function".into()); }
        let action = find_action(&self.design, &invocation.concept, &invocation.action).ok_or_else(|| "pending action no longer exists".to_string())?;
        validate_values(&format!("{}.{} output", invocation.concept, invocation.action), action.get("outputs"), &outputs)?;
        let function = find_function(&self.design, &invocation.function).ok_or_else(|| format!("unknown function '{}'", invocation.function))?;
        validate_values(&format!("function '{}' output", invocation.function), function.get("outputs"), &outputs)?;
        let mut transitions_out = Vec::new();
        for transition in action.get("transitions").and_then(Value::as_array).into_iter().flatten() {
            let name = transition.get("state").and_then(Value::as_str).unwrap_or_default();
            let from = transition.get("from").and_then(Value::as_str).unwrap_or_default();
            let to = transition.get("to").and_then(Value::as_str).unwrap_or_default();
            let concept = self.design.get("concepts").and_then(Value::as_array).and_then(|concepts| concepts.iter().find(|concept| concept.get("id").and_then(Value::as_str) == Some(invocation.concept.as_str()))).ok_or_else(|| format!("unknown concept '{}'", invocation.concept))?;
            let state_values = concept.get("state").and_then(|state| state.get(name)).and_then(|field| field.get("values")).and_then(Value::as_array).ok_or_else(|| format!("unknown state '{}.{}'", invocation.concept, name))?;
            if !state_values.iter().any(|value| value.as_str() == Some(to)) { return Err(format!("'{}' is not a value of state '{}.{}'", to, invocation.concept, name)); }
            self.state.insert(format!("{}.{}", invocation.concept, name), to.into());
            transitions_out.push(StateChange { concept: invocation.concept.clone(), state: name.into(), from: from.into(), to: to.into() });
        }
        let mut handoffs = Vec::new();
        for sync in self.design.get("synchronizations").and_then(Value::as_array).into_iter().flatten() {
            let when = &sync["when"];
            if when.get("concept").and_then(Value::as_str) != Some(&invocation.concept) || when.get("action").and_then(Value::as_str) != Some(&invocation.action) { continue; }
            if let Some(pattern) = when.get("path").and_then(Value::as_str) {
                let Some(path) = outputs.get("path").and_then(Value::as_str) else { continue; };
                if !glob_matches(pattern, path) { continue; }
            }
            let then = &sync["then"];
            let target_concept = then.get("concept").and_then(Value::as_str).unwrap_or_default();
            let target_action = then.get("action").and_then(Value::as_str).unwrap_or_default();
            let mut mapped = Data::new();
            if let Some(fields) = then.get("with").and_then(Value::as_object) {
                for (target, expr) in fields {
                    let source = expr.as_str().and_then(|s| s.strip_prefix("$event.")).ok_or_else(|| format!("invalid mapping in synchronization '{}'", sync["id"].as_str().unwrap_or("?")))?;
                    let value = outputs.get(source).ok_or_else(|| format!("unresolved event field '{source}'"))?;
                    mapped.insert(target.clone(), value.clone());
                }
            }
            let target = find_action(&self.design, target_concept, target_action).ok_or_else(|| format!("unknown synchronization target '{target_concept}.{target_action}'"))?;
            validate_values(&format!("{}.{} mapped input", target_concept, target_action), target.get("inputs"), &mapped)?;
            let id = sync.get("id").and_then(Value::as_str).unwrap_or_default().to_string();
            handoffs.push(id.clone());
            self.queue.push_back(QueuedAction { concept: target_concept.into(), action: target_action.into(), inputs: mapped, via: id });
        }
        self.approval_granted = false;
        Ok(StepResult { invocation, outputs, transitions: transitions_out, handoffs })
    }

}

fn find_action<'a>(design: &'a Value, concept: &str, action: &str) -> Option<&'a Value> {
    design.get("concepts")?.as_array()?.iter().find(|c| c.get("id").and_then(Value::as_str) == Some(concept))?.get("actions")?.as_array()?.iter().find(|a| a.get("id").and_then(Value::as_str) == Some(action))
}

fn find_function<'a>(design: &'a Value, id: &str) -> Option<&'a Value> {
    design.get("functions")?.as_array()?.iter().find(|function| function.get("id").and_then(Value::as_str) == Some(id))
}

fn validate_values(label: &str, contract: Option<&Value>, values: &Data) -> Result<(), String> {
    let contract = contract.and_then(Value::as_object).ok_or_else(|| format!("{label} contract is missing"))?;
    for (name, kind) in contract {
        let value = values.get(name).ok_or_else(|| format!("{label} is missing '{name}'"))?;
        let kind = kind.as_str().unwrap_or_default();
        let valid = match kind { "string" => value.is_string(), "number" => value.is_number(), "boolean" => value.is_boolean(), _ => false };
        if !valid { return Err(format!("{label} '{name}' must be {kind}")); }
    }
    if let Some(extra) = values.keys().find(|key| !contract.contains_key(*key)) { return Err(format!("{label} contains undeclared field '{extra}'")); }
    Ok(())
}

fn glob_matches(pattern: &str, path: &str) -> bool {
    fn matches(p: &[u8], s: &[u8]) -> bool {
        if p.is_empty() { return s.is_empty(); }
        if p[0] == b'*' {
            let double = p.get(1) == Some(&b'*'); let rest = if double { &p[2..] } else { &p[1..] };
            if matches(rest, s) { return true; }
            return s.iter().enumerate().any(|(i, ch)| (double || *ch != b'/') && matches(rest, &s[i + 1..]));
        }
        if p[0] == b'?' { return !s.is_empty() && s[0] != b'/' && matches(&p[1..], &s[1..]); }
        !s.is_empty() && p[0] == s[0] && matches(&p[1..], &s[1..])
    }
    matches(pattern.as_bytes(), path.as_bytes())
}

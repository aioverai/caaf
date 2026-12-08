use serde::Deserialize;
use serde_json::Value;
use std::{collections::{BTreeMap, BTreeSet, VecDeque}, env, fs, io::{self, Write}, path::Path, process, process::Command};

type Fields = BTreeMap<String, String>;

#[derive(Debug, Deserialize)]
struct Design {
    schema: String,
    id: String,
    #[serde(default)]
    functions: Vec<Function>,
    #[serde(default)]
    concepts: Vec<Concept>,
    #[serde(default)]
    synchronizations: Vec<Synchronization>,
    #[serde(default)]
    ignored_paths: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct Function {
    id: String,
    #[serde(default)]
    inputs: Fields,
    #[serde(default)]
    outputs: Fields,
    #[serde(default = "default_effect")]
    effect: String,
    #[serde(default)]
    requires_approval: bool,
}

fn default_effect() -> String { "none".into() }

#[derive(Debug, Deserialize)]
struct Concept {
    id: String,
    #[serde(default)]
    state: BTreeMap<String, StateField>,
    #[serde(default)]
    actions: Vec<Action>,
}

#[derive(Debug, Deserialize)]
struct StateField {
    values: Vec<String>,
    initial: String,
}

#[derive(Debug, Deserialize)]
struct Action {
    id: String,
    #[serde(default)]
    inputs: Fields,
    #[serde(default)]
    outputs: Fields,
    uses: String,
    #[serde(default)]
    guidance: Option<String>,
    #[serde(default)]
    transitions: Vec<Transition>,
}

#[derive(Debug, Deserialize)]
struct Transition {
    state: String,
    from: String,
    to: String,
}

#[derive(Debug, Deserialize)]
struct Synchronization {
    id: String,
    when: Endpoint,
    then: TargetEndpoint,
}

#[derive(Debug, Deserialize)]
struct Endpoint {
    concept: String,
    action: String,
    #[serde(default)]
    path: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TargetEndpoint {
    concept: String,
    action: String,
    #[serde(default)]
    with: BTreeMap<String, String>,
}

#[derive(Clone)]
struct ActionRef {
    inputs: Fields,
    outputs: Fields,
    guidance: Option<String>,
    uses: String,
    effect: String,
    requires_approval: bool,
}

#[derive(Debug, Deserialize)]
struct DemoFixture {
    schema: String,
    design: String,
    entry: DemoEntry,
    handlers: BTreeMap<String, DemoHandler>,
}

#[derive(Debug, Deserialize)]
struct DemoEntry {
    concept: String,
    action: String,
    inputs: BTreeMap<String, Value>,
}

#[derive(Debug, Deserialize)]
struct DemoHandler {
    #[serde(default)]
    notice: Option<String>,
    outputs: BTreeMap<String, Value>,
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.as_slice() {
        [command, path] if command == "check" => check_command(path),
        [command, path, flag, base] if command == "gate" && flag == "--base" => gate_command(path, base),
        [command, path, endpoint, rest @ ..] if command == "plan" => plan_command(path, endpoint, rest),
        [command, path, endpoint, rest @ ..] if command == "run" => run_command(path, endpoint, rest),
        _ => {
            eprintln!("usage:\n  caaf check <design.json>\n  caaf gate <design.json> --base <git-ref>\n  caaf plan <design.json> <Concept.action> [--event key=value ...]\n  caaf run <design.json> <Concept.action> --input key=value ...");
            process::exit(2);
        }
    }
}

fn read_design(path: &str) -> Design {
    let raw = match fs::read_to_string(path) {
        Ok(raw) => raw,
        Err(error) => { eprintln!("cannot read {path}: {error}"); process::exit(2); }
    };
    match serde_json::from_str(&raw) {
        Ok(design) => design,
        Err(error) => { eprintln!("invalid design JSON: {error}"); process::exit(2); }
    }
}

fn check_command(path: &str) {
    let design = read_design(path);
    let errors = lint(&design);
    if errors.is_empty() {
        println!("OK  {} — {} concept(s), {} function(s), {} synchronization(s)",
            design.id, design.concepts.len(), design.functions.len(), design.synchronizations.len());
    } else {
        for error in &errors { println!("ERROR {error}"); }
        println!("{} error(s)", errors.len());
        process::exit(1);
    }
}

fn gate_command(path: &str, base: &str) {
    if base.starts_with('-') || base.trim().is_empty() {
        eprintln!("invalid base ref");
        process::exit(2);
    }
    let design = read_design(path);
    let errors = lint(&design);
    if !errors.is_empty() {
        for error in errors { println!("ERROR {error}"); }
        process::exit(1);
    }
    let changed_paths = match git_changed_paths(base) {
        Ok(paths) => paths,
        Err(error) => { eprintln!("cannot inspect Git diff: {error}"); process::exit(2); }
    };
    if changed_paths.is_empty() {
        println!("OK  no changed paths between {base} and HEAD");
        return;
    }

    let actions = action_index(&design);
    let mut grouped: BTreeMap<String, Vec<(String, String, String)>> = BTreeMap::new();
    let mut unmapped = Vec::new();
    for changed_path in &changed_paths {
        if design.ignored_paths.iter().any(|pattern| glob_matches(pattern, changed_path)) { continue; }
        let mut matched = false;
        for sync in &design.synchronizations {
            let Some(pattern) = sync.when.path.as_deref() else { continue; };
            if !glob_matches(pattern, changed_path) { continue; }
            matched = true;
            if let Some(action) = actions.get(&(sync.then.concept.clone(), sync.then.action.clone())) {
                let guidance = action.guidance.clone().unwrap_or_else(|| "Review this action against its concept contract.".into());
                grouped.entry(sync.then.concept.clone()).or_default().push((changed_path.clone(), sync.id.clone(), guidance));
            }
        }
        if !matched { unmapped.push(changed_path.clone()); }
    }

    println!("DIFF  {} changed path(s) from {base}...HEAD", changed_paths.len());
    for (concept, mut impacts) in grouped {
        impacts.sort();
        impacts.dedup();
        println!("\nCONCEPT {concept}");
        let mut shown_guidance = BTreeSet::new();
        for (changed_path, sync, guidance) in impacts {
            println!("  path: {changed_path}\n  via:  when/then '{sync}'");
            shown_guidance.insert(guidance);
        }
        for guidance in shown_guidance { println!("  suggest: {guidance}"); }
    }
    for path in &unmapped { println!("\nUNMAPPED {path} — add a when/then path contract or explicitly ignore it"); }
    if !unmapped.is_empty() { process::exit(1); }
    println!("\nOK  all changed paths are covered by concept synchronizations");
}

fn plan_command(path: &str, endpoint: &str, args: &[String]) {
    let design = read_design(path);
    let errors = lint(&design);
    if !errors.is_empty() {
        for error in errors { println!("ERROR {error}"); }
        process::exit(1);
    }

    let Some((source_concept, source_action)) = endpoint.split_once('.') else {
        eprintln!("invalid action '{endpoint}'; expected Concept.action");
        process::exit(2);
    };
    let actions = action_index(&design);
    let key = (source_concept.to_string(), source_action.to_string());
    let Some(source) = actions.get(&key) else {
        eprintln!("unknown action '{endpoint}'");
        process::exit(1);
    };

    let mut event = BTreeMap::new();
    let mut index = 0;
    while index < args.len() {
        if args[index] != "--event" || index + 1 >= args.len() {
            eprintln!("invalid plan arguments; use --event key=value");
            process::exit(2);
        }
        let Some((name, value)) = args[index + 1].split_once('=') else {
            eprintln!("invalid event value '{}'; expected key=value", args[index + 1]);
            process::exit(2);
        };
        if event.insert(name.to_string(), value.to_string()).is_some() {
            eprintln!("duplicate event field '{name}'");
            process::exit(2);
        }
        index += 2;
    }

    if event.len() != source.outputs.len() {
        eprintln!("event for '{endpoint}' must provide every declared output field");
        process::exit(1);
    }
    for (name, kind) in &source.outputs {
        let Some(value) = event.get(name) else {
            eprintln!("event for '{endpoint}' is missing output '{name}'");
            process::exit(1);
        };
        if !value_matches_type(value, kind) {
            eprintln!("event field '{name}' must be a {kind}, got '{value}'");
            process::exit(1);
        }
    }
    if event.keys().any(|name| !source.outputs.contains_key(name)) {
        eprintln!("event contains a field not declared as an output of '{endpoint}'");
        process::exit(1);
    }

    println!("PLAN {} — {endpoint}", design.id);
    println!("  event: {}", format_fields(&event));
    for transition in target_transitions(&design, source_concept, source_action) {
        println!("  transition: {}.{} {}: {} → {}", source_concept, source_action, transition.state, transition.from, transition.to);
    }
    let mut planned = 0;
    for sync in &design.synchronizations {
        if sync.when.concept != source_concept || sync.when.action != source_action { continue; }
        if let Some(pattern) = &sync.when.path {
            let Some(path_value) = event.get("path") else { continue; };
            if !glob_matches(pattern, path_value) { continue; }
        }
        let target_key = (sync.then.concept.clone(), sync.then.action.clone());
        let Some(target) = actions.get(&target_key) else { continue; };
        let mapped: BTreeMap<String, String> = sync.then.with.iter().filter_map(|(field, expr)| {
            expr.strip_prefix("$event.").and_then(|source_field| event.get(source_field))
                .map(|value| (field.clone(), value.clone()))
        }).collect();
        planned += 1;
        println!("  when/then {}: {}.{} → {}.{}", sync.id, sync.when.concept, sync.when.action, sync.then.concept, sync.then.action);
        println!("    inputs: {}", format_fields(&mapped));
        println!("    function: {} (effect: {})", target.uses, target.effect);
        if target.requires_approval { println!("    boundary: approval required before write"); }
        for transition in target_transitions(&design, &sync.then.concept, &sync.then.action) {
            println!("    transition: {}.{} {}: {} → {}", sync.then.concept, sync.then.action, transition.state, transition.from, transition.to);
        }
    }
    if planned == 0 {
        println!("  no matching synchronizations");
    }
    println!("NOTE  plan only; function implementations are not invoked and state is not changed");
}

fn run_command(path: &str, endpoint: &str, args: &[String]) {
    let design = read_design(path);
    let errors = lint(&design);
    if !errors.is_empty() {
        for error in errors { println!("ERROR {error}"); }
        process::exit(1);
    }
    if design.id != "agent-workspace-change" {
        eprintln!("run currently supports only the agent-workspace-change demo model");
        process::exit(1);
    }
    let fixture_path = Path::new(path).with_file_name("agent-workspace.demo.json");
    let fixture = read_demo_fixture(&fixture_path);
    if fixture.schema != "caaf.demo.handlers.v1" || fixture.design != design.id {
        eprintln!("demo fixture schema/design does not match '{}'; refusing to run", design.id);
        process::exit(1);
    }
    let Some((concept, action)) = endpoint.split_once('.') else {
        eprintln!("invalid action '{endpoint}'; expected Concept.action");
        process::exit(2);
    };
    let actions = action_index(&design);
    let start_key = (concept.to_string(), action.to_string());
    let Some(start) = actions.get(&start_key) else {
        eprintln!("unknown action '{endpoint}'");
        process::exit(1);
    };

    let mut provided = BTreeMap::new();
    let mut index = 0;
    while index < args.len() {
        if args[index] != "--input" || index + 1 >= args.len() {
            eprintln!("invalid run arguments; use --input key=value");
            process::exit(2);
        }
        let Some((name, raw_value)) = args[index + 1].split_once('=') else {
            eprintln!("invalid input '{}'; expected key=value", args[index + 1]);
            process::exit(2);
        };
        if provided.contains_key(name) {
            eprintln!("duplicate input '{name}'");
            process::exit(2);
        }
        let Some(kind) = start.inputs.get(name) else {
            eprintln!("action '{endpoint}' has no input '{name}'");
            process::exit(1);
        };
        match parse_runtime_value(raw_value, kind) {
            Ok(value) => { provided.insert(name.to_string(), value); }
            Err(error) => { eprintln!("{error}"); process::exit(1); }
        }
        index += 2;
    }
    let default_endpoint = format!("{}.{}", fixture.entry.concept, fixture.entry.action);
    let mut inputs = if endpoint == default_endpoint { fixture.entry.inputs.clone() } else { BTreeMap::new() };
    inputs.extend(provided);
    if inputs.len() != start.inputs.len() {
        let missing: Vec<_> = start.inputs.keys().filter(|name| !inputs.contains_key(*name)).cloned().collect();
        eprintln!("action '{endpoint}' is missing input(s): {}", missing.join(", "));
        process::exit(1);
    }

    println!("HARNESS {} — demo handlers only", design.id);
    println!("No LLM or application code is connected. Workspace writes are simulated.");
    let mut states = initial_states(&design);
    let mut queue = VecDeque::from([(concept.to_string(), action.to_string(), inputs, String::from("entry"))]);
    let mut step = 0usize;
    while let Some((current_concept, current_action, action_inputs, cause)) = queue.pop_front() {
        step += 1;
        if step > 32 {
            eprintln!("STOP  harness step limit reached (32); possible synchronization cycle");
            process::exit(1);
        }
        let key = (current_concept.clone(), current_action.clone());
        let Some(action_ref) = actions.get(&key) else {
            eprintln!("STOP  unknown target action '{}.{}'", current_concept, current_action);
            process::exit(1);
        };
        if let Err(error) = validate_runtime_values(&format!("{}.{} input", current_concept, current_action), &action_ref.inputs, &action_inputs) {
            eprintln!("STOP  {error}");
            process::exit(1);
        }
        for transition in target_transitions(&design, &current_concept, &current_action) {
            let state_key = (current_concept.clone(), transition.state.clone());
            let current = states.get(&state_key).map(String::as_str).unwrap_or("");
            if current != transition.from {
                eprintln!("STOP  {}.{} requires {}={}, current state is '{}'", current_concept, current_action, transition.state, transition.from, current);
                process::exit(1);
            }
        }

        if action_ref.requires_approval {
            println!("\nVALVE CLOSED — approval required before {}.{}", current_concept, current_action);
            println!("Effect: {}", action_ref.effect);
            for field in ["summary", "affected_resources", "risk", "proposed_changes"] {
                if let Some(value) = action_inputs.get(field) { println!("{field}: {}", display_runtime_value(value)); }
            }
            println!("Mapped inputs: {}", serde_json::to_string(&action_inputs).unwrap_or_default());
            print!("Type 'approve' to open the valve for this demo step; anything else denies: ");
            if io::stdout().flush().is_err() {
                eprintln!("\nSTOP  could not display approval prompt");
                process::exit(1);
            }
            let mut decision = String::new();
            if io::stdin().read_line(&mut decision).is_err() || !decision.trim().eq_ignore_ascii_case("approve") {
                println!("\nDENIED — effect handler was not invoked; flow stopped");
                process::exit(1);
            }
            println!("APPROVED — opening valve for this action only");
        }

        println!("\nSTEP {step} — {current_concept}.{current_action} (via {cause}) using {} ({})", action_ref.uses, action_ref.effect);
        let outputs = match demo_handler(&fixture, &action_ref.uses, &action_inputs) {
            Ok(outputs) => outputs,
            Err(error) => { eprintln!("STOP  {error}"); process::exit(1); }
        };
        if let Err(error) = validate_runtime_values(&format!("{}.{} output", current_concept, current_action), &action_ref.outputs, &outputs) {
            eprintln!("STOP  demo handler violated contract: {error}");
            process::exit(1);
        }
        for transition in target_transitions(&design, &current_concept, &current_action) {
            states.insert((current_concept.clone(), transition.state.clone()), transition.to.clone());
            println!("STATE  {}.{} {}: {} → {}", current_concept, current_action, transition.state, transition.from, transition.to);
        }
        println!("EVENT  {}.{} {}", current_concept, current_action, serde_json::to_string(&outputs).unwrap_or_default());

        for sync in &design.synchronizations {
            if sync.when.concept != current_concept || sync.when.action != current_action { continue; }
            if let Some(pattern) = &sync.when.path {
                let Some(event_path) = outputs.get("path").and_then(Value::as_str) else { continue; };
                if !glob_matches(pattern, event_path) { continue; }
            }
            let mapped = sync.then.with.iter().filter_map(|(field, expression)| {
                expression.strip_prefix("$event.").and_then(|source_field| outputs.get(source_field))
                    .map(|value| (field.clone(), value.clone()))
            }).collect();
            println!("PIPE   {} → {}.{}", sync.id, sync.then.concept, sync.then.action);
            queue.push_back((sync.then.concept.clone(), sync.then.action.clone(), mapped, sync.id.clone()));
        }
    }
    println!("\nHARNESS COMPLETE — in-memory demo only; no files or external services changed");
}

fn parse_runtime_value(raw: &str, kind: &str) -> Result<Value, String> {
    match kind {
        "string" => Ok(Value::String(raw.to_string())),
        "number" => serde_json::from_str::<Value>(raw).ok().filter(Value::is_number)
            .ok_or_else(|| format!("input must be a JSON number, got '{raw}'")),
        "boolean" => serde_json::from_str::<Value>(raw).ok().filter(Value::is_boolean)
            .ok_or_else(|| format!("input must be true or false, got '{raw}'")),
        _ => Err(format!("unsupported runtime type '{kind}'")),
    }
}

fn validate_runtime_values(label: &str, contract: &Fields, values: &BTreeMap<String, Value>) -> Result<(), String> {
    for (name, kind) in contract {
        let Some(value) = values.get(name) else { return Err(format!("{label} is missing '{name}'")); };
        let matches = match kind.as_str() {
            "string" => value.is_string(), "number" => value.is_number(), "boolean" => value.is_boolean(), _ => false,
        };
        if !matches { return Err(format!("{label} '{name}' must be {kind}")); }
    }
    if let Some(extra) = values.keys().find(|name| !contract.contains_key(*name)) {
        return Err(format!("{label} contains undeclared field '{extra}'"));
    }
    Ok(())
}

fn initial_states(design: &Design) -> BTreeMap<(String, String), String> {
    let mut values = BTreeMap::new();
    for concept in &design.concepts {
        for (name, field) in &concept.state {
            values.insert((concept.id.clone(), name.clone()), field.initial.clone());
        }
    }
    values
}

fn read_demo_fixture(path: &Path) -> DemoFixture {
    let raw = match fs::read_to_string(path) {
        Ok(raw) => raw,
        Err(error) => { eprintln!("cannot read demo fixture {}: {error}", path.display()); process::exit(2); }
    };
    match serde_json::from_str(&raw) {
        Ok(fixture) => fixture,
        Err(error) => { eprintln!("invalid demo fixture JSON: {error}"); process::exit(2); }
    }
}

fn demo_handler(fixture: &DemoFixture, function: &str, input: &BTreeMap<String, Value>) -> Result<BTreeMap<String, Value>, String> {
    let Some(handler) = fixture.handlers.get(function) else {
        return Err(format!("no handler is registered for function '{function}'; demo harness fails closed"));
    };
    if let Some(notice) = &handler.notice { println!("DEMO ADAPTER — {notice}"); }
    handler.outputs.iter().map(|(name, value)| {
        expand_demo_value(value, input).map(|value| (name.clone(), value))
    }).collect()
}

fn expand_demo_value(value: &Value, input: &BTreeMap<String, Value>) -> Result<Value, String> {
    match value {
        Value::String(template) => {
            let mut expanded = String::new();
            let mut remaining = template.as_str();
            while let Some(start) = remaining.find("{{input.") {
                expanded.push_str(&remaining[..start]);
                let token = &remaining[start + 8..];
                let Some(end) = token.find("}}") else { return Err("unterminated demo input template".into()); };
                let name = &token[..end];
                let Some(value) = input.get(name) else { return Err(format!("demo template references missing input '{name}'")); };
                expanded.push_str(&display_runtime_value(value));
                remaining = &token[end + 2..];
            }
            expanded.push_str(remaining);
            Ok(Value::String(expanded))
        }
        Value::Array(items) => items.iter().map(|item| expand_demo_value(item, input)).collect::<Result<Vec<_>, _>>().map(Value::Array),
        Value::Object(fields) => fields.iter().map(|(name, value)| {
            expand_demo_value(value, input).map(|value| (name.clone(), value))
        }).collect::<Result<serde_json::Map<_, _>, _>>().map(Value::Object),
        other => Ok(other.clone()),
    }
}

fn display_runtime_value(value: &Value) -> String {
    value.as_str().map(str::to_string).unwrap_or_else(|| value.to_string())
}

fn value_matches_type(value: &str, kind: &str) -> bool {
    match kind {
        "string" => true,
        "number" => value.parse::<f64>().map(|number| number.is_finite()).unwrap_or(false),
        "boolean" => value == "true" || value == "false",
        _ => false,
    }
}

fn format_fields(fields: &BTreeMap<String, String>) -> String {
    if fields.is_empty() { return "{}".into(); }
    let values: Vec<String> = fields.iter().map(|(key, value)| format!("{key}={value}")).collect();
    format!("{{{}}}", values.join(", "))
}

fn target_transitions<'a>(design: &'a Design, concept_id: &str, action_id: &str) -> &'a [Transition] {
    design.concepts.iter().find(|concept| concept.id == concept_id)
        .and_then(|concept| concept.actions.iter().find(|action| action.id == action_id))
        .map(|action| action.transitions.as_slice()).unwrap_or(&[])
}

fn git_changed_paths(base: &str) -> Result<Vec<String>, String> {
    let range = format!("{base}...HEAD");
    let output = Command::new("git")
        .args(["diff", "--name-only", "--diff-filter=ACDMRTUXB", &range, "--"])
        .output().map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    let text = String::from_utf8(output.stdout).map_err(|error| error.to_string())?;
    let mut paths: Vec<String> = text.lines().map(|line| line.replace('\\', "/")).filter(|line| !line.is_empty()).collect();
    paths.sort();
    paths.dedup();
    Ok(paths)
}

fn action_index(design: &Design) -> BTreeMap<(String, String), ActionRef> {
    let mut actions = BTreeMap::new();
    let functions: BTreeMap<&str, &Function> = design.functions.iter().map(|function| (function.id.as_str(), function)).collect();
    for concept in &design.concepts {
        for action in &concept.actions {
            let function = functions.get(action.uses.as_str());
            actions.insert((concept.id.clone(), action.id.clone()), ActionRef {
                inputs: action.inputs.clone(), outputs: action.outputs.clone(), guidance: action.guidance.clone(),
                uses: action.uses.clone(),
                effect: function.map(|function| function.effect.clone()).unwrap_or_default(),
                requires_approval: function.map(|function| function.requires_approval).unwrap_or(false),
            });
        }
    }
    actions
}

fn glob_matches(pattern: &str, path: &str) -> bool {
    fn matches(p: &[u8], s: &[u8]) -> bool {
        if p.is_empty() { return s.is_empty(); }
        if p[0] == b'*' {
            let double = p.get(1) == Some(&b'*');
            let rest = if double { &p[2..] } else { &p[1..] };
            if matches(rest, s) { return true; }
            return s.iter().enumerate().any(|(i, ch)| (double || *ch != b'/') && matches(rest, &s[i + 1..]));
        }
        if p[0] == b'?' { return !s.is_empty() && s[0] != b'/' && matches(&p[1..], &s[1..]); }
        !s.is_empty() && p[0] == s[0] && matches(&p[1..], &s[1..])
    }
    matches(pattern.as_bytes(), path.as_bytes())
}

fn lint(design: &Design) -> Vec<String> {
    let mut errors = Vec::new();
    if design.schema != "caaf.design.v1" {
        errors.push(format!("design: unsupported schema '{}'", design.schema));
    }
    if design.id.trim().is_empty() { errors.push("design: id must not be empty".into()); }

    let mut functions = BTreeMap::new();
    for function in &design.functions {
        if functions.insert(function.id.clone(), function).is_some() {
            errors.push(format!("function '{}': duplicate id", function.id));
        }
        check_fields(&format!("function '{}' inputs", function.id), &function.inputs, &mut errors);
        check_fields(&format!("function '{}' outputs", function.id), &function.outputs, &mut errors);
        if !["none", "read", "write"].contains(&function.effect.as_str()) {
            errors.push(format!("function '{}': effect must be none, read, or write", function.id));
        }
        if function.effect == "write" && !function.requires_approval {
            errors.push(format!("function '{}': write effect must require approval", function.id));
        }
    }

    let mut concepts = BTreeMap::new();
    let mut actions = BTreeMap::new();
    for concept in &design.concepts {
        if concepts.insert(concept.id.clone(), concept).is_some() {
            errors.push(format!("concept '{}': duplicate id", concept.id));
        }
        for (name, field) in &concept.state {
            let values: BTreeSet<_> = field.values.iter().collect();
            if field.values.is_empty() || values.len() != field.values.len() {
                errors.push(format!("concept '{}'.state.{}: values must be non-empty and unique", concept.id, name));
            }
            if !field.values.iter().any(|value| value == &field.initial) {
                errors.push(format!("concept '{}'.state.{}: initial value '{}' is not declared", concept.id, name, field.initial));
            }
        }
        for action in &concept.actions {
            let key = (concept.id.clone(), action.id.clone());
            let function = functions.get(&action.uses);
            if actions.insert(key, ActionRef {
                inputs: action.inputs.clone(), outputs: action.outputs.clone(), guidance: action.guidance.clone(),
                uses: action.uses.clone(),
                effect: function.map(|function| function.effect.clone()).unwrap_or_default(),
                requires_approval: function.map(|function| function.requires_approval).unwrap_or(false),
            }).is_some() {
                errors.push(format!("concept '{}': duplicate action id '{}'", concept.id, action.id));
            }
            check_fields(&format!("action '{}.{}' inputs", concept.id, action.id), &action.inputs, &mut errors);
            check_fields(&format!("action '{}.{}' outputs", concept.id, action.id), &action.outputs, &mut errors);
            match functions.get(&action.uses) {
                None => errors.push(format!("action '{}.{}': unknown function '{}'", concept.id, action.id, action.uses)),
                Some(function) => {
                    compare_fields(&format!("action '{}.{}' inputs", concept.id, action.id), &action.inputs, &function.inputs, &mut errors);
                    compare_fields(&format!("action '{}.{}' outputs", concept.id, action.id), &action.outputs, &function.outputs, &mut errors);
                }
            }
            for transition in &action.transitions {
                match concept.state.get(&transition.state) {
                    None => errors.push(format!("action '{}.{}': unknown state '{}'", concept.id, action.id, transition.state)),
                    Some(state) => {
                        if !state.values.contains(&transition.from) {
                            errors.push(format!("action '{}.{}': '{}' is not a value of state '{}'", concept.id, action.id, transition.from, transition.state));
                        }
                        if !state.values.contains(&transition.to) {
                            errors.push(format!("action '{}.{}': '{}' is not a value of state '{}'", concept.id, action.id, transition.to, transition.state));
                        }
                    }
                }
            }
        }
    }

    let mut sync_ids = BTreeSet::new();
    for sync in &design.synchronizations {
        if !sync_ids.insert(&sync.id) { errors.push(format!("synchronization '{}': duplicate id", sync.id)); }
        let source = actions.get(&(sync.when.concept.clone(), sync.when.action.clone()));
        let target = actions.get(&(sync.then.concept.clone(), sync.then.action.clone()));
        if source.is_none() {
            errors.push(format!("synchronization '{}': unknown source action '{}.{}'", sync.id, sync.when.concept, sync.when.action));
        }
        if target.is_none() {
            errors.push(format!("synchronization '{}': unknown target action '{}.{}'", sync.id, sync.then.concept, sync.then.action));
        }
        if let (Some(source), Some(target)) = (source, target) {
            if let Some(pattern) = &sync.when.path {
                if pattern.trim().is_empty() { errors.push(format!("synchronization '{}': path pattern must not be empty", sync.id)); }
                if source.outputs.get("path").map(String::as_str) != Some("string") {
                    errors.push(format!("synchronization '{}': path-filtered source action must emit a string 'path'", sync.id));
                }
            }
            for (target_field, expression) in &sync.then.with {
                let Some(target_type) = target.inputs.get(target_field) else {
                    errors.push(format!("synchronization '{}': target action has no input '{}'", sync.id, target_field));
                    continue;
                };
                let Some(source_field) = expression.strip_prefix("$event.") else {
                    errors.push(format!("synchronization '{}': mapping '{}' must use a $event.<output> reference", sync.id, target_field));
                    continue;
                };
                match source.outputs.get(source_field) {
                    None => errors.push(format!("synchronization '{}': source action has no output '{}'", sync.id, source_field)),
                    Some(source_type) if source_type != target_type => errors.push(format!("synchronization '{}': type mismatch {} ({}) → {} ({})", sync.id, source_field, source_type, target_field, target_type)),
                    _ => {}
                }
            }
            for required in target.inputs.keys() {
                if !sync.then.with.contains_key(required) {
                    errors.push(format!("synchronization '{}': target input '{}' is not mapped", sync.id, required));
                }
            }
        }
    }
    errors.sort();
    errors
}

fn check_fields(label: &str, fields: &Fields, errors: &mut Vec<String>) {
    for (name, kind) in fields {
        if !["string", "number", "boolean"].contains(&kind.as_str()) {
            errors.push(format!("{label}: field '{name}' has unsupported type '{kind}'"));
        }
    }
}

fn compare_fields(label: &str, declared: &Fields, implementation: &Fields, errors: &mut Vec<String>) {
    if declared != implementation {
        errors.push(format!("{label}: action contract does not match the referenced function contract"));
    }
}

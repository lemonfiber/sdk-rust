use serde_json::{Map, Value};

use crate::artefact::Artefact;
use crate::schema::{DEPRECATED, SECRET};

const READ: &[&str] = &[
    "$comment",
    "$defs",
    "$ref",
    "$schema",
    "additionalProperties",
    "anyOf",
    "const",
    "default",
    "description",
    "enum",
    "examples",
    "exclusiveMaximum",
    "exclusiveMinimum",
    "format",
    "items",
    "maxItems",
    "maxLength",
    "maximum",
    "minItems",
    "minLength",
    "minimum",
    "oneOf",
    "pattern",
    "prefixItems",
    "properties",
    "required",
    "title",
    "type",
    "uniqueItems",
    DEPRECATED,
    SECRET,
];

const DESCENDED: &[&str] = &[
    "additionalProperties",
    "allOf",
    "anyOf",
    "items",
    "not",
    "oneOf",
    "prefixItems",
];

const NAMED: &[&str] = &["$defs", "properties"];

pub fn unread(schema: &Value, at: &str, problems: &mut Vec<String>) {
    let Some(fields) = schema.as_object() else {
        return;
    };
    let beyond: Vec<&str> = fields
        .keys()
        .map(String::as_str)
        .filter(|key| !READ.contains(key))
        .collect();
    if !beyond.is_empty() {
        problems.push(format!(
            "{at} uses {}, which this generator does not read",
            beyond.join(", ")
        ));
    }
    for (key, value) in fields {
        for (step, inner) in beneath(key, value) {
            unread(inner, &format!("{at}/{step}"), problems);
        }
    }
}

fn beneath<'a>(key: &str, value: &'a Value) -> Vec<(String, &'a Value)> {
    match value {
        Value::Object(named) if NAMED.contains(&key) => named
            .iter()
            .map(|(name, inner)| (format!("{key}/{name}"), inner))
            .collect(),
        Value::Array(inners) if DESCENDED.contains(&key) => inners
            .iter()
            .enumerate()
            .map(|(place, inner)| (format!("{key}/{place}"), inner))
            .collect(),
        inner if DESCENDED.contains(&key) => vec![(key.to_owned(), inner)],
        _ => Vec::new(),
    }
}

pub fn unread_in(artefact: &Artefact, problems: &mut Vec<String>) {
    for (name, schema) in &artefact.defs {
        unread(schema, &format!("the definition {name}"), problems);
    }
    for (kind, schema) in &artefact.kinds {
        unread(schema, &format!("the kind {kind}"), problems);
    }
    for body in &artefact.bodies {
        unread(
            &body.schema,
            &format!("the body of {}", body.route),
            problems,
        );
    }
}

const BRANCHES: &[&str] = &["oneOf", "anyOf"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    Field,
    Branch,
    Elsewhere,
    Unwritten,
}

fn is_typed(fields: &Map<String, Value>, wanted: &str) -> bool {
    match fields.get("type") {
        Some(Value::Array(types)) => types.iter().any(|one| one == wanted),
        one => one.is_some_and(|one| one == wanted),
    }
}

fn place_in(fields: &Map<String, Value>, key: &str, place: Place) -> Place {
    let union = BRANCHES
        .iter()
        .copied()
        .find(|branches| fields.contains_key(*branches));
    match key {
        _ if place == Place::Unwritten => Place::Unwritten,
        "oneOf" | "anyOf" if union == Some(key) => Place::Branch,
        "properties" if is_typed(fields, "object") => {
            if place == Place::Branch || union.is_some() {
                Place::Elsewhere
            } else {
                Place::Field
            }
        }
        "additionalProperties" if union.is_none() && is_typed(fields, "object") => Place::Elsewhere,
        "items" if fields.contains_key("prefixItems") => Place::Unwritten,
        "items" | "prefixItems" if union.is_none() && is_typed(fields, "array") => Place::Elsewhere,
        _ => Place::Unwritten,
    }
}

fn misplaced(schema: &Value, at: &str, place: Place, problems: &mut Vec<String>) {
    let Some(fields) = schema.as_object() else {
        return;
    };
    match fields.get(SECRET) {
        None | Some(Value::Bool(false)) => {}
        Some(Value::Bool(true)) if place == Place::Field => {}
        Some(Value::Bool(true)) => problems.push(format!(
            "{at} is marked {SECRET} where this generator writes no field it keeps out of what is debugged"
        )),
        Some(other) => problems.push(format!(
            "{at} is marked {SECRET} as {other}, which is neither true nor false"
        )),
    }
    for (key, value) in fields {
        let inner = place_in(fields, key, place);
        for (step, held) in beneath(key, value) {
            misplaced(held, &format!("{at}/{step}"), inner, problems);
        }
    }
}

pub fn secrets_beside_the_data_in(envelope: &Value, file: &str, problems: &mut Vec<String>) {
    let mut beside = envelope.clone();
    if let Some(Value::Object(listed)) = beside.get_mut("properties") {
        listed.remove("data");
    }
    misplaced(&beside, file, Place::Unwritten, problems);
}

pub fn misplaced_secrets_in(artefact: &Artefact, problems: &mut Vec<String>) {
    for (name, schema) in &artefact.defs {
        misplaced(
            schema,
            &format!("the definition {name}"),
            Place::Elsewhere,
            problems,
        );
    }
    for (kind, schema) in &artefact.kinds {
        misplaced(
            schema,
            &format!("the kind {kind}"),
            Place::Elsewhere,
            problems,
        );
    }
    for body in &artefact.bodies {
        misplaced(
            &body.schema,
            &format!("the body of {}", body.route),
            Place::Elsewhere,
            problems,
        );
    }
    for action in &artefact.actions {
        for (name, schema) in &action.arguments {
            misplaced(
                schema,
                &format!("the action {} argument {name}", action.name),
                Place::Field,
                problems,
            );
        }
    }
}

#[cfg(test)]
mod tests;

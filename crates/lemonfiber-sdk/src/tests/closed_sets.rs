use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::{json, Map, Value};

use super::examples::contract;
use super::Outcome;
use crate::envelope::{raw, Raw};

/// A word no closed set of the contract lists.
const NEWER: &str = "a-word-from-a-newer-stack";

/// The fewest closed sets the contract's examples have ever reached.
const FEWEST_SETS: usize = 100;

type Failed = Box<dyn std::error::Error>;

/// One word of a closed set in an answer.
struct Place {
    /// The set it is of.
    of: String,
    /// Where it stands, a key or an index at a time.
    path: Vec<String>,
    /// Whether it is the key a variant is held under, rather than a value.
    is_key: bool,
}

/// The definitions the contract's schemas name.
struct Definitions(BTreeMap<String, Value>);

fn read(path: &Path) -> Result<Value, Failed> {
    Ok(serde_json::from_slice(&std::fs::read(path)?)?)
}

fn under<'a>(schema: &'a Value, key: &str) -> &'a Value {
    schema.get(key).unwrap_or(&Value::Null)
}

fn beneath(path: &[String], step: &str) -> Vec<String> {
    path.iter()
        .cloned()
        .chain(std::iter::once(step.to_owned()))
        .collect()
}

/// What `schema` declares of the value held under `key`.
fn declared<'a>(schema: &'a Value, key: &str) -> &'a Value {
    [
        under(under(schema, "properties"), key),
        under(schema, "additionalProperties"),
        under(schema, "items"),
    ]
    .into_iter()
    .find(|one| one.is_object())
    .unwrap_or(&Value::Null)
}

/// Everything `value` holds, each by the key or the index it is held under.
fn held(value: &Value) -> Vec<(String, &Value)> {
    match value {
        Value::Object(fields) => fields.iter().map(|(key, one)| (key.clone(), one)).collect(),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .map(|(at, one)| (at.to_string(), one))
            .collect(),
        _ => Vec::new(),
    }
}

impl Definitions {
    fn vendored() -> Result<Self, Failed> {
        let mut all = BTreeMap::new();
        for entry in std::fs::read_dir(contract().join("defs"))? {
            let path = entry?.path();
            all.insert(named(&path)?, read(&path)?);
        }
        Ok(Self(all))
    }

    /// Each word of a closed set `schema` lists that `value` holds, and what stands under it.
    fn places(&self, schema: &Value, value: &Value, of: &str, path: &[String]) -> Vec<Place> {
        if let Some(reference) = under(schema, "$ref").as_str() {
            let name = Path::new(reference)
                .file_stem()
                .and_then(std::ffi::OsStr::to_str)
                .unwrap_or_default();
            return self
                .0
                .get(name)
                .map(|one| self.places(one, value, name, path))
                .unwrap_or_default();
        }
        let listed = ["oneOf", "anyOf"]
            .into_iter()
            .filter_map(|key| under(schema, key).as_array())
            .flatten()
            .flat_map(|variant| self.chosen(variant, value, of, path));
        let within = held(value).into_iter().flat_map(|(key, one)| {
            let at = beneath(path, &key);
            self.places(declared(schema, &key), one, &at.join("."), &at)
        });
        listed.chain(within).collect()
    }

    /// The word that says `value` is `variant` where it is, and what stands under it.
    fn chosen(&self, variant: &Value, value: &Value, of: &str, path: &[String]) -> Vec<Place> {
        if variant.get("$ref").is_some() {
            return self.places(variant, value, of, path);
        }
        let Some(fields) = value.as_object() else {
            let is_it = value.is_string() && variant.get("const") == Some(value);
            return Vec::from_iter(is_it.then(|| Place {
                of: of.to_owned(),
                path: path.to_vec(),
                is_key: false,
            }));
        };
        let Some((picked, is_key)) = picked(variant, fields) else {
            return Vec::new();
        };
        let mut found = vec![Place {
            of: of.to_owned(),
            path: beneath(path, picked),
            is_key,
        }];
        found.extend(self.places(variant, value, of, path));
        found
    }
}

/// The tag or the key that picks `variant` where `fields` is that one, and whether it is the key.
fn picked<'a>(variant: &'a Value, fields: &'a Map<String, Value>) -> Option<(&'a str, bool)> {
    let properties = under(variant, "properties").as_object()?;
    if let Some((tag, property)) = properties
        .iter()
        .find(|(_, property)| property.get("const").is_some())
    {
        return (fields.get(tag) == property.get("const")).then_some((tag, false));
    }
    let key = fields.keys().next()?;
    (fields.len() == 1 && properties.contains_key(key)).then_some((key, true))
}

/// `value` with the word at `path` one its set does not list.
fn renamed(value: &Value, path: &[String], is_key: bool) -> Value {
    let Some((step, rest)) = path.split_first() else {
        return Value::from(NEWER);
    };
    match value {
        Value::Object(fields) => fields
            .iter()
            .map(|(key, one)| {
                if key != step {
                    (key.clone(), one.clone())
                } else if is_key && rest.is_empty() {
                    (NEWER.to_owned(), one.clone())
                } else {
                    (key.clone(), renamed(one, rest, is_key))
                }
            })
            .collect(),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .map(|(at, one)| {
                if at.to_string() == *step {
                    renamed(one, rest, is_key)
                } else {
                    one.clone()
                }
            })
            .collect(),
        _ => value.clone(),
    }
}

fn named(path: &Path) -> Result<String, Failed> {
    let stem = path.file_stem().and_then(std::ffi::OsStr::to_str);
    Ok(stem.ok_or("a file of the contract has no name")?.to_owned())
}

/// Whether `got` holds everything `sent` does. A field sent as null may be left out, and
/// one the client fills in where it was left out may stand beside the rest.
fn carries(got: &Value, sent: &Value) -> bool {
    match (got, sent) {
        (Value::Object(got), Value::Object(sent)) => sent.iter().all(|(key, one)| {
            got.get(key)
                .map_or(one.is_null(), |held| carries(held, one))
        }),
        (Value::Array(got), Value::Array(sent)) => {
            got.len() == sent.len() && got.iter().zip(sent).all(|(got, sent)| carries(got, sent))
        }
        _ => got == sent,
    }
}

/// What `answer` carries once this client has read it as its kind and written it again.
fn through(answer: &Value) -> Result<Value, Failed> {
    let envelope = raw(&serde_json::to_vec(answer)?).and_then(Raw::payload)?;
    let written = serde_json::to_value(envelope.data)?;
    Ok(under(&written, "data").clone())
}

#[test]
fn a_word_the_contract_does_not_name_is_handed_on_wherever_an_answer_holds_one() -> Outcome {
    let definitions = Definitions::vendored()?;
    let mut sets = BTreeSet::new();
    for entry in std::fs::read_dir(contract().join("examples/kinds"))? {
        let path = entry?.path();
        let kind = named(&path)?;
        let answer = read(&path)?;
        let schema = read(&contract().join("kinds").join(format!("{kind}.json")))?;
        let data = under(under(&schema, "properties"), "data");
        for place in definitions.places(data, under(&answer, "data"), &kind, &[]) {
            let sent = renamed(under(&answer, "data"), &place.path, place.is_key);
            let mut newer = answer.clone();
            if let Some(fields) = newer.as_object_mut() {
                fields.insert("data".to_owned(), sent.clone());
            }
            let at = format!("{kind} at {}", place.path.join("."));
            let got = through(&newer).map_err(|why| format!("{at}: {why}"))?;
            assert!(carries(&got, &sent), "{at}: not all of it is there");
            sets.insert(place.of);
        }
    }
    assert!(sets.len() >= FEWEST_SETS, "only {} sets", sets.len());
    Ok(())
}

#[test]
fn an_answer_missing_or_changing_what_was_sent_does_not_carry_it() {
    let sent = json!({ "state": NEWER, "held": [1, { "why": null }] });
    assert!(carries(
        &json!({ "state": NEWER, "held": [1, {}], "more": null }),
        &sent
    ));
    for got in [
        json!({ "state": "ready", "held": [1, {}] }),
        json!({ "held": [1, {}] }),
        json!({ "state": NEWER, "held": [1] }),
        json!({ "state": NEWER, "held": null }),
    ] {
        assert!(!carries(&got, &sent), "{got}");
    }
}

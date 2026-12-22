use std::fmt::Debug;
use std::path::Path;

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

use super::examples::contract;
use super::Outcome;
use crate::contract::concealed::{ALL, MARKER};

const SECRET: &str = "x-lemonfiber-secret";

pub(crate) struct Holding {
    pub(crate) name: &'static str,
    pub(crate) shown: &'static [&'static str],
    pub(crate) secrets: &'static [&'static str],
    pub(crate) json: &'static str,
    pub(crate) read: fn(&str) -> serde_json::Result<(String, Value)>,
}

pub(crate) fn read<T: Debug + Serialize + DeserializeOwned>(
    json: &str,
) -> serde_json::Result<(String, Value)> {
    let held: T = serde_json::from_str(json)?;
    let debugged = format!("{held:?}");
    Ok((debugged, serde_json::to_value(held)?))
}

fn marks_in(node: &Value) -> usize {
    match node {
        Value::Object(fields) => {
            usize::from(fields.get(SECRET) == Some(&Value::Bool(true)))
                + fields.values().map(marks_in).sum::<usize>()
        }
        Value::Array(items) => items.iter().map(marks_in).sum(),
        _ => 0,
    }
}

fn marked(directory: &Path) -> Result<usize, Box<dyn std::error::Error>> {
    let mut marks = 0;
    for entry in std::fs::read_dir(directory)? {
        let path = entry?.path();
        marks += if path.is_dir() {
            marked(&path)?
        } else {
            marks_in(&serde_json::from_slice(&std::fs::read(&path)?)?)
        };
    }
    Ok(marks)
}

#[test]
fn every_value_the_contract_marks_secret_is_held_and_never_debugged() -> Outcome {
    let marks = marked(&contract())?;
    assert!(marks > 0, "the vendored contract marks no value secret");
    assert_eq!(
        ALL.iter()
            .map(|holding| holding.secrets.len())
            .sum::<usize>(),
        marks,
        "the generated list holds a different number of secrets than the contract marks"
    );
    for holding in ALL {
        let name = holding.name;
        let given: Value = serde_json::from_str(holding.json)?;
        let (debugged, kept) =
            (holding.read)(holding.json).map_err(|why| format!("{name}: {why}"))?;
        for hidden in holding.secrets {
            let value = given
                .get(hidden)
                .ok_or_else(|| format!("{name} is given no `{hidden}`"))?;
            assert!(
                value.to_string().contains(MARKER),
                "{name}: a value it conceals is given no marker"
            );
            assert!(
                kept.get(hidden) == Some(value),
                "{name} does not hold a value it conceals as given"
            );
        }
        assert!(
            !debugged.contains(MARKER),
            "{name} shows a secret when debugged"
        );
        assert!(
            debugged.starts_with(&format!("{name} {{ ")) && debugged.ends_with(".. }"),
            "{name} is not debugged as itself with the rest left out"
        );
        for field in holding.shown {
            assert!(
                debugged.contains(&format!("{field}: ")),
                "{name} hides `{field}`, which is not secret"
            );
        }
    }
    Ok(())
}

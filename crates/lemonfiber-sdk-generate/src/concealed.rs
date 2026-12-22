use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde_json::{Map, Value};

use crate::emit::listed;
use crate::names::{literal, screaming};
use crate::schema::{Body, Field, Holds, Shape, Shaped, Ty, Variant};

pub const MARKER: &str = "a-secret-never-shown";

const SHOWN: &str = "shown";

type Shapes = BTreeMap<String, Shape>;

pub fn holding(fields: &[Field]) -> bool {
    fields.iter().any(|field| field.secret)
}

pub fn shown(field: &Field) -> &str {
    field.ident.trim_start_matches("r#")
}

pub fn module(shaped: &Shaped) -> String {
    let mut text = format!(
        "//! Every type holding a value the contract marks secret, each with a value of it in\n\
         //! JSON whose every secret is [`MARKER`].\n\n\
         /// What every secret in [`ALL`] is.\npub(crate) const MARKER: &str = {};\n\n\
         /// Every type holding a value the contract marks secret.\n\
         pub(crate) const ALL: &[crate::tests::secrets::Holding] = &[\n",
        literal(MARKER)
    );
    let structs = shaped
        .shapes
        .values()
        .filter_map(|shape| match &shape.body {
            Body::Struct(fields) => Some((&shape.name, "", fields)),
            _ => None,
        });
    let actions = shaped
        .actions
        .iter()
        .map(|action| (&action.ident, "actions::", &action.fields));
    let mut samples = String::new();
    for (name, module, fields) in structs
        .chain(actions)
        .filter(|(_, _, fields)| holding(fields))
    {
        let (secrets, others): (Vec<&Field>, Vec<&Field>) =
            fields.iter().partition(|field| field.secret);
        let named: Vec<&str> = others.into_iter().map(shown).collect();
        let secrets: Vec<&str> = secrets.iter().map(|field| field.json.as_str()).collect();
        let sample = screaming(name);
        let _ = writeln!(
            text,
            "crate::tests::secrets::Holding {{\nname: {},\nshown: &[{}],\nsecrets: &[{}],\njson: {sample},\nread: crate::tests::secrets::read::<super::{module}{name}>,\n}},",
            literal(name),
            listed(&named),
            listed(&secrets),
        );
        let _ = writeln!(
            samples,
            "\nconst {sample}: &str = {};",
            literal(&object(fields, &shaped.shapes, false).to_string())
        );
    }
    text.push_str("];\n");
    text.push_str(&samples);
    text
}

fn object(fields: &[Field], shapes: &Shapes, secret: bool) -> Value {
    Value::Object(
        fields
            .iter()
            .map(|field| {
                let value = sample(&field.ty, shapes, secret || field.secret);
                (field.json.clone(), value)
            })
            .collect(),
    )
}

fn sample(ty: &Ty, shapes: &Shapes, secret: bool) -> Value {
    match ty {
        Ty::Str => Value::from(if secret { MARKER } else { SHOWN }),
        Ty::Bool => Value::Bool(false),
        Ty::Int(_) => Value::from(0),
        Ty::Float => Value::from(0.0),
        Ty::Unit | Ty::Json => Value::Null,
        Ty::Opt(_) if !secret => Value::Null,
        Ty::Opt(inner) | Ty::Boxed(inner) => sample(inner, shapes, secret),
        Ty::List(item) => Value::Array(if secret {
            vec![sample(item, shapes, true)]
        } else {
            Vec::new()
        }),
        Ty::Map(value) => {
            let mut map = Map::new();
            if secret {
                map.insert(MARKER.to_owned(), sample(value, shapes, true));
            }
            Value::Object(map)
        }
        Ty::Tuple(places) => Value::Array(
            places
                .iter()
                .map(|place| sample(place, shapes, secret))
                .collect(),
        ),
        Ty::Named(name) => shapes
            .get(name)
            .map_or(Value::Null, |shape| body(&shape.body, shapes, secret)),
    }
}

fn body(body: &Body, shapes: &Shapes, secret: bool) -> Value {
    let first = |variants: &[Variant]| {
        variants.first().map(|variant| {
            let wire = variant.wire.clone().unwrap_or_else(|| variant.name.clone());
            (wire, held(&variant.holds, shapes, secret))
        })
    };
    match body {
        Body::Struct(fields) => object(fields, shapes, secret),
        Body::Alias(ty) => sample(ty, shapes, secret),
        Body::External(variants) => match first(variants) {
            Some((wire, Some(held))) => Value::Object([(wire, held)].into_iter().collect()),
            Some((wire, None)) => Value::String(wire),
            None => Value::Null,
        },
        Body::Tagged { tag, variants } => first(variants).map_or(Value::Null, |(wire, held)| {
            let mut fields = match held {
                Some(Value::Object(fields)) => fields,
                _ => Map::new(),
            };
            fields.insert(tag.clone(), Value::String(wire));
            Value::Object(fields)
        }),
        Body::Untagged(variants) => first(variants)
            .and_then(|(_, held)| held)
            .unwrap_or(Value::Null),
    }
}

fn held(holds: &Holds, shapes: &Shapes, secret: bool) -> Option<Value> {
    match holds {
        Holds::Nothing => None,
        Holds::One(ty) => Some(sample(ty, shapes, secret)),
        Holds::Fields(fields) => Some(object(fields, shapes, secret)),
    }
}

#[cfg(test)]
mod tests;

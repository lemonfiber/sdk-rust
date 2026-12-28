use serde_json::{json, Value};

use super::{sample, Shapes, MARKER};
use crate::schema::{Body, Field, Holds, Shape, Ty, Variant};

fn field(json: &str, ty: Ty, secret: bool) -> Field {
    Field {
        json: json.to_owned(),
        ident: json.to_owned(),
        doc: None,
        ty,
        secret,
        deprecated: false,
    }
}

fn variant(name: &str, wire: Option<&str>, holds: Holds) -> Variant {
    Variant {
        name: name.to_owned(),
        wire: wire.map(str::to_owned),
        doc: None,
        holds,
    }
}

fn shapes(bodies: Vec<(&str, Body)>) -> Shapes {
    bodies
        .into_iter()
        .map(|(name, body)| {
            let shape = Shape {
                name: name.to_owned(),
                doc: None,
                body,
            };
            (name.to_owned(), shape)
        })
        .collect()
}

fn named(name: &str) -> Ty {
    Ty::Named(name.to_owned())
}

#[test]
fn a_value_is_written_for_every_type_with_the_marker_wherever_it_is_secret() {
    let shapes = shapes(vec![
        ("Code", Body::Alias(Ty::Str)),
        (
            "Pair",
            Body::Struct(vec![
                field("left", Ty::Str, false),
                field("right", Ty::Str, true),
                field("rest", Ty::Opt(Box::new(Ty::Str)), false),
            ]),
        ),
    ]);
    let text = || Box::new(Ty::Str);
    for (ty, shown, secret) in [
        (Ty::Str, json!("shown"), json!(MARKER)),
        (Ty::Bool, json!(false), json!(false)),
        (Ty::Int("u8"), json!(0), json!(0)),
        (Ty::Float, json!(0.0), json!(0.0)),
        (Ty::Unit, Value::Null, Value::Null),
        (Ty::Json, Value::Null, Value::Null),
        (Ty::Opt(text()), Value::Null, json!(MARKER)),
        (Ty::Boxed(text()), json!("shown"), json!(MARKER)),
        (Ty::List(text()), json!([]), json!([MARKER])),
        (Ty::Map(text()), json!({}), json!({ MARKER: MARKER })),
        (
            Ty::Tuple(vec![Ty::Bool, Ty::Str]),
            json!([false, "shown"]),
            json!([false, MARKER]),
        ),
        (named("Code"), json!("shown"), json!(MARKER)),
        (
            named("Pair"),
            json!({ "left": "shown", "right": MARKER, "rest": null }),
            json!({ "left": MARKER, "right": MARKER, "rest": MARKER }),
        ),
        (named("Absent"), Value::Null, Value::Null),
    ] {
        assert_eq!(sample(&ty, &shapes, false), shown, "{ty:?}");
        assert_eq!(sample(&ty, &shapes, true), secret, "{ty:?}");
    }
}

#[test]
fn an_enum_is_written_as_its_first_variant_the_way_it_is_tagged() {
    let empty = variant("Empty", Some("empty"), Holds::Nothing);
    let one = |ty| variant("One", None, Holds::One(ty));
    let fields = variant(
        "Ready",
        Some("ready"),
        Holds::Fields(vec![field("reason", Ty::Str, false)]),
    );
    let tagged = |variants| Body::Tagged {
        tag: "panel".to_owned(),
        variants,
    };
    let shapes = shapes(vec![
        (
            "ExternalNothing",
            Body::External(vec![empty.clone(), fields.clone()]),
        ),
        ("ExternalOne", Body::External(vec![one(Ty::Bool)])),
        ("ExternalFields", Body::External(vec![fields.clone()])),
        ("ExternalNone", Body::External(Vec::new())),
        ("TaggedFields", tagged(vec![fields.clone(), empty.clone()])),
        ("TaggedNothing", tagged(vec![empty.clone()])),
        ("TaggedOne", tagged(vec![one(named("Inner"))])),
        ("TaggedText", tagged(vec![one(Ty::Str)])),
        ("TaggedNone", tagged(Vec::new())),
        (
            "UntaggedOne",
            Body::Untagged(vec![one(Ty::Str), empty.clone()]),
        ),
        ("UntaggedNothing", Body::Untagged(vec![empty])),
        ("UntaggedFields", Body::Untagged(vec![fields])),
        ("UntaggedNone", Body::Untagged(Vec::new())),
        (
            "Inner",
            Body::Struct(vec![field("depth", Ty::Int("u32"), false)]),
        ),
    ]);
    for (name, written) in [
        ("ExternalNothing", json!("empty")),
        ("ExternalOne", json!({ "One": false })),
        ("ExternalFields", json!({ "ready": { "reason": "shown" } })),
        ("ExternalNone", Value::Null),
        (
            "TaggedFields",
            json!({ "panel": "ready", "reason": "shown" }),
        ),
        ("TaggedNothing", json!({ "panel": "empty" })),
        ("TaggedOne", json!({ "panel": "One", "depth": 0 })),
        ("TaggedText", json!({ "panel": "One" })),
        ("TaggedNone", Value::Null),
        ("UntaggedOne", json!("shown")),
        ("UntaggedNothing", Value::Null),
        ("UntaggedFields", json!({ "reason": "shown" })),
        ("UntaggedNone", Value::Null),
    ] {
        assert_eq!(sample(&named(name), &shapes, false), written, "{name}");
    }
}

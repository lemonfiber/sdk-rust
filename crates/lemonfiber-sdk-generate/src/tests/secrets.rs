use std::fs;

use serde_json::json;

use super::{edited, refuses, set, words, Outcome};
use crate::schema::SECRET;
use crate::{run, GENERATED};

#[test]
fn a_shape_holding_a_secret_is_debugged_without_it() -> Outcome {
    let root = edited(set(
        "defs/Status_of_Things.json",
        "/properties/as",
        json!({ "type": "string", SECRET: true }),
    ))?;
    run(&words(&["generate"]), root.path())?;
    let shapes = fs::read_to_string(root.path().join(GENERATED).join("shapes_s.rs"))?;

    assert!(shapes.contains(
        "#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]\npub struct StatusOfThings {"
    ));
    assert!(shapes.contains("impl std::fmt::Debug for StatusOfThings {"));
    assert!(shapes.contains(".field(\"size\", &self.size)"));
    assert!(shapes.contains(".finish_non_exhaustive()"));
    assert!(!shapes.contains("&self.r#as"));
    Ok(())
}

#[test]
fn an_action_taking_a_secret_is_debugged_without_it() -> Outcome {
    let root = edited(set(
        "actions/restart.json",
        "/arguments/1/type",
        json!({ "default": null, "type": ["string", "null"], SECRET: true }),
    ))?;
    run(&words(&["generate"]), root.path())?;
    let restart = fs::read_to_string(root.path().join(GENERATED).join("actions_r.rs"))?;

    assert!(restart.contains(
        "#[derive(Clone, Default, PartialEq, serde::Serialize)]\n#[cfg_attr(test, derive(serde::Deserialize))]\npub struct RestartAction {"
    ));
    assert!(restart.contains("impl std::fmt::Debug for RestartAction {"));
    assert!(restart.contains(".field(\"forms\", &self.forms)"));
    assert!(!restart.contains("&self.offer"));
    Ok(())
}

#[test]
fn an_action_that_must_be_given_a_secret_has_no_default_and_is_debugged_without_it() -> Outcome {
    let root = edited(set(
        "actions/restart.json",
        "/arguments/1/type",
        json!({ "type": "string", SECRET: true }),
    ))?;
    run(&words(&["generate"]), root.path())?;
    let restart = fs::read_to_string(root.path().join(GENERATED).join("actions_r.rs"))?;

    assert!(restart.contains(
        "#[derive(Clone, PartialEq, serde::Serialize)]\n#[cfg_attr(test, derive(serde::Deserialize))]\npub struct RestartAction {"
    ));
    assert!(restart.contains("impl std::fmt::Debug for RestartAction {"));
    assert!(!restart.contains("&self.offer"));
    Ok(())
}

#[test]
fn a_shape_holding_no_secret_keeps_its_derived_debug() -> Outcome {
    let root = edited(|_| {})?;
    run(&words(&["generate"]), root.path())?;
    let shapes = fs::read_to_string(root.path().join(GENERATED).join("shapes_s.rs"))?;

    assert!(shapes.contains(
        "#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]\npub struct StatusOfThings {"
    ));
    assert!(!shapes.contains("impl std::fmt::Debug for"));
    let concealed = fs::read_to_string(root.path().join(GENERATED).join("concealed.rs"))?;
    assert!(concealed.contains("pub(crate) const ALL: &[crate::tests::secrets::Holding] = &[];"));
    Ok(())
}

#[test]
fn every_type_holding_a_secret_is_listed_with_a_value_whose_every_secret_is_the_marker() -> Outcome
{
    let root = edited(|files| {
        set(
            "defs/Status_of_Things.json",
            "/properties/as/x-lemonfiber-secret",
            json!(true),
        )(files);
        set(
            "actions/restart.json",
            "/arguments/1/type/x-lemonfiber-secret",
            json!(true),
        )(files);
    })?;
    run(&words(&["generate"]), root.path())?;
    let generated = root.path().join(GENERATED);
    let concealed = fs::read_to_string(generated.join("concealed.rs"))?;

    assert!(fs::read_to_string(generated.join("mod.rs"))?
        .contains("#[cfg(test)]\npub(crate) mod concealed;"));
    assert!(concealed.contains("pub(crate) const MARKER: &str = \"a-secret-never-shown\";"));
    assert_eq!(
        concealed
            .matches("crate::tests::secrets::Holding {")
            .count(),
        2
    );
    assert!(concealed.contains(
        "        name: \"RestartAction\",\n        shown: &[\"forms\", \"level\", \"sides\", \"dry_run\"],\n        secrets: &[\"offer\"],\n        json: RESTART_ACTION,\n        read: crate::tests::secrets::read::<super::actions::RestartAction>,\n"
    ));
    assert!(concealed.contains(
        "const RESTART_ACTION: &str = \"{\\\"dry_run\\\":null,\\\"forms\\\":null,\\\"level\\\":null,\\\"offer\\\":\\\"a-secret-never-shown\\\",\\\"sides\\\":null}\";"
    ));
    assert!(concealed.contains(
        "        secrets: &[\"as\"],\n        json: STATUS_OF_THINGS,\n        read: crate::tests::secrets::read::<super::StatusOfThings>,\n"
    ));
    assert!(concealed.contains("\\\"as\\\":\\\"a-secret-never-shown\\\""));
    assert_eq!(concealed.matches("a-secret-never-shown").count(), 3);
    Ok(())
}

#[test]
fn a_secret_in_a_variant_is_refused_rather_than_debugged() -> Outcome {
    refuses(
        set(
            "defs/Panel.json",
            "/oneOf/0/properties/data",
            json!({ "type": "object", "properties": { "reason": { "type": "string" } }, "required": ["reason"], SECRET: true }),
        ),
        "the definition Panel/oneOf/0/properties/data is marked x-lemonfiber-secret where this generator writes no field",
    )
}

#[test]
fn a_secret_marked_where_no_field_is_written_is_refused_by_where() -> Outcome {
    for (file, pointer, saying) in [
        (
            "defs/Status_of_Things.json",
            "/x-lemonfiber-secret",
            "the definition Status_of_Things is marked",
        ),
        (
            "defs/Status_of_Things.json",
            "/properties/names/items/x-lemonfiber-secret",
            "the definition Status_of_Things/properties/names/items is marked",
        ),
        (
            "defs/Status_of_Things.json",
            "/properties/by_name/additionalProperties/x-lemonfiber-secret",
            "the definition Status_of_Things/properties/by_name/additionalProperties is marked",
        ),
        (
            "defs/Status_of_Things.json",
            "/properties/pair/prefixItems/1/x-lemonfiber-secret",
            "the definition Status_of_Things/properties/pair/prefixItems/1 is marked",
        ),
        (
            "defs/Status_of_Things.json",
            "/properties/either/anyOf/1/x-lemonfiber-secret",
            "the definition Status_of_Things/properties/either/anyOf/1 is marked",
        ),
        (
            "bodies/setup-answer.json",
            "/oneOf/0/properties/vpn/x-lemonfiber-secret",
            "the body of /api/setup/answer/oneOf/0/properties/vpn is marked",
        ),
        (
            "kinds/status.json",
            "/x-lemonfiber-secret",
            "kinds/status.json is marked",
        ),
        (
            "kinds/pull.json",
            "/properties/data/x-lemonfiber-secret",
            "the kind pull is marked",
        ),
        (
            "kinds/status.json",
            "/properties/kind/x-lemonfiber-secret",
            "kinds/status.json/properties/kind is marked",
        ),
        (
            "actions/restart.json",
            "/arguments/1/x-lemonfiber-secret",
            "actions/restart.json: an argument carries x-lemonfiber-secret",
        ),
        (
            "reads.json",
            "/0/parameters/0/x-lemonfiber-secret",
            "a parameter of /api/status carries x-lemonfiber-secret",
        ),
    ] {
        refuses(set(file, pointer, json!(true)), saying)?;
    }
    Ok(())
}

#[test]
fn a_secret_beneath_what_the_generator_does_not_write_is_refused() -> Outcome {
    for held in [
        json!({ "properties": { "x": { "type": "string", SECRET: true } } }),
        json!({ "type": "string", "properties": { "x": { "type": "string", SECRET: true } } }),
        json!({ "items": { "type": "object", "properties": { "x": { "type": "string", SECRET: true } } } }),
        json!({ "additionalProperties": { "type": "object", "properties": { "x": { "type": "string", SECRET: true } } } }),
        json!({ "type": "array", "prefixItems": [{ "type": "string" }], "items": { "type": "object", "properties": { "x": { "type": "string", SECRET: true } } } }),
    ] {
        refuses(
            set("defs/Status_of_Things.json", "/properties/anything", held),
            "properties/x is marked x-lemonfiber-secret where this generator writes no field",
        )?;
    }
    Ok(())
}

#[test]
fn a_secret_inside_an_object_a_variant_holds_is_debugged_without_it() -> Outcome {
    let root = edited(set(
        "defs/Panel.json",
        "/oneOf/0/properties/data/properties/reason/x-lemonfiber-secret",
        json!(true),
    ))?;
    run(&words(&["generate"]), root.path())?;
    let shapes = fs::read_to_string(root.path().join(GENERATED).join("shapes_p.rs"))?;

    assert!(shapes.contains("impl std::fmt::Debug for PanelReadyData {"));
    assert!(!shapes.contains("&self.reason"));
    Ok(())
}

#[test]
fn a_mark_that_is_not_a_boolean_is_refused_rather_than_read_as_no_secret() -> Outcome {
    for value in [json!("true"), json!(1), json!(null), json!({})] {
        refuses(
            set(
                "defs/Status_of_Things.json",
                "/properties/as/x-lemonfiber-secret",
                value,
            ),
            "the definition Status_of_Things/properties/as is marked x-lemonfiber-secret as",
        )?;
    }
    Ok(())
}

#[test]
fn a_secret_inside_an_object_a_field_holds_is_debugged_without_it() -> Outcome {
    let root = edited(set(
        "defs/Status_of_Things.json",
        "/properties/inner/properties/x/x-lemonfiber-secret",
        json!(true),
    ))?;
    run(&words(&["generate"]), root.path())?;
    let shapes = fs::read_to_string(root.path().join(GENERATED).join("shapes_s.rs"))?;

    assert!(shapes.contains("impl std::fmt::Debug for StatusOfThingsInner {"));
    assert!(!shapes.contains("&self.x"));
    Ok(())
}

#[test]
fn a_mark_saying_false_holds_no_secret() -> Outcome {
    let root = edited(set(
        "defs/Status_of_Things.json",
        "/properties/as/x-lemonfiber-secret",
        json!(false),
    ))?;
    run(&words(&["generate"]), root.path())?;
    let shapes = fs::read_to_string(root.path().join(GENERATED).join("shapes_s.rs"))?;

    assert!(!shapes.contains("impl std::fmt::Debug for"));
    Ok(())
}

#[test]
fn a_secret_beside_a_reference_or_a_union_is_read_as_the_field_s() -> Outcome {
    for (pointer, held) in [
        ("/properties/level/x-lemonfiber-secret", "&self.level"),
        ("/properties/maybe/x-lemonfiber-secret", "&self.maybe"),
        ("/properties/mode/x-lemonfiber-secret", "&self.mode"),
    ] {
        let root = edited(set("defs/Status_of_Things.json", pointer, json!(true)))?;
        run(&words(&["generate"]), root.path())?;
        let shapes = fs::read_to_string(root.path().join(GENERATED).join("shapes_s.rs"))?;

        assert!(shapes.contains("impl std::fmt::Debug for StatusOfThings {"));
        assert!(!shapes.contains(held));
    }
    Ok(())
}

#[test]
fn a_field_that_goes_away_is_written_as_deprecated_and_no_other_is() -> Outcome {
    let root = edited(set(
        "defs/Status_of_Things.json",
        "/properties/as",
        json!({ "type": "string", "deprecated": true, SECRET: true }),
    ))?;
    run(&words(&["generate"]), root.path())?;
    let shapes = fs::read_to_string(root.path().join(GENERATED).join("shapes_s.rs"))?;

    let marked = "#[deprecated(note = \"this field is going away\")]";
    assert_eq!(shapes.matches(marked).count(), 1);
    assert!(shapes
        .split_once(marked)
        .is_some_and(|(_, after)| after.lines().take(3).any(|line| line.contains("r#as"))));
    Ok(())
}

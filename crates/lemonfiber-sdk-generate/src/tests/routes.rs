use std::collections::BTreeMap;
use std::fs;

use serde_json::{json, Value};

use super::{edited, laid_out, refuses, remove, set, tree, words, Outcome};
use crate::{run, GENERATED};

#[test]
fn a_body_taken_at_a_route_with_a_name_in_it_is_written_for_the_routes_words() -> Outcome {
    let root = edited(set(
        "index.json",
        "/bodies/~1api~1keys~1{name}",
        json!("bodies/setup-answer.json"),
    ))?;
    run(&words(&["generate"]), root.path())?;
    let mut every = String::new();
    for entry in fs::read_dir(root.path().join(GENERATED))? {
        every.push_str(&fs::read_to_string(entry?.path())?);
    }
    assert!(every.contains("pub enum KeysNameBody"), "{every}");
    Ok(())
}

#[test]
fn every_route_is_written_with_its_method_path_body_and_kinds() -> Outcome {
    let root = laid_out(&tree())?;
    run(&words(&["generate"]), root.path())?;
    let generated = root.path().join(GENERATED);
    let routes = fs::read_to_string(generated.join("routes.rs"))?;
    assert!(routes.contains(
        "crate::Route {\n        method: crate::Method::Delete,\n        path: \"/api/keys/{name}\",\n        body: true,\n        kinds: &[\"status\"],\n    },"
    ), "{routes}");
    assert!(routes.contains("method: crate::Method::Get,") && routes.contains("kinds: &[],"));
    assert!(
        routes.contains("method: crate::Method::Post,")
            && routes.contains("kinds: &[\"status\", \"pull\"],")
    );
    Ok(())
}

#[test]
fn a_fixed_segment_may_join_its_words_with_an_underscore() -> Outcome {
    refuses(
        set(
            "routes/keys-name.json",
            "/0/path",
            json!("/api/keys/{name}/query_range"),
        ),
        "routes/keys-name.json: route 0: /api/keys/{name}/query_range is listed at /api/keys/{name}",
    )
}

#[test]
fn a_route_this_cannot_write_is_refused() -> Outcome {
    let keys = "routes/keys-name.json";
    refuses(
        |files: &mut BTreeMap<String, Value>| {
            files.insert(keys.to_owned(), json!({}));
        },
        "routes/keys-name.json: the routes are not a list",
    )?;
    refuses(
        set(keys, "/0", json!(1)),
        "routes/keys-name.json: route 0 is not an object",
    )?;
    refuses(
        set(keys, "/0/method", json!("PATCH")),
        "routes/keys-name.json: route 0: \"PATCH\" is not one of GET, POST, DELETE",
    )?;
    refuses(
        set(keys, "/0/path", json!("/keys")),
        "routes/keys-name.json: route 0: \"/keys\" is not a route's path",
    )?;
    refuses(
        set(keys, "/0/path", json!("/api/keys")),
        "routes/keys-name.json: route 0: /api/keys is listed at /api/keys/{name}",
    )?;
    refuses(
        set(keys, "/0/body", json!("yes")),
        "routes/keys-name.json: route 0: body is not true or false",
    )?;
    refuses(
        set(keys, "/0/kinds", json!(["nothing"])),
        "routes/keys-name.json: route 0: /api/keys/{name} answers with nothing",
    )?;
    refuses(
        |files: &mut BTreeMap<String, Value>| {
            if let Some(Value::Array(listed)) = files.get_mut(keys) {
                listed.push(json!({ "method": "DELETE", "path": "/api/keys/{name}", "body": true, "kinds": [] }));
            }
        },
        "routes/keys-name.json: route 1: DELETE /api/keys/{name} is listed twice",
    )?;
    refuses(set(keys, "/0/extra", json!(1)), "carries extra")?;
    refuses(
        set("index.json", "/routes/~1api~1keys~1{name}", json!(1)),
        "the routes at /api/keys/{name} name no file",
    )?;
    refuses(
        set("index.json", "/routes", json!("routes.json")),
        "the index lists the routes at no path",
    )?;
    refuses(
        remove("index.json", "", "routes"),
        "the index lists the routes at no path",
    )?;
    Ok(())
}

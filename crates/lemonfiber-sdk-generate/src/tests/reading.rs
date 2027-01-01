use std::fs;

use serde_json::Value;

use super::{Outcome, edited, refused_with, remove, repository, words};
use crate::{CONTRACT, run};

fn page(reads: &str) -> String {
    format!(
        "# Contract\n\n## Reading\n\nEach command:\n\n```\n{reads}\n```\n\n### A part of it\n\n```text\nGET /api/version\n```\n\n## Live state\n\n```\nGET /api/events\n```\n"
    )
}

fn spec_with(text: &str) -> Result<tempfile::TempDir, Box<dyn std::error::Error>> {
    let spec = tempfile::tempdir()?;
    let at = spec.path().join("20-architecture/contracts");
    fs::create_dir_all(&at)?;
    fs::write(at.join("web-api.md"), text)?;
    Ok(spec)
}

#[test]
fn the_reads_this_client_reaches_are_held_to_the_contract_page_both_ways() -> Outcome {
    let listed: Value = serde_json::from_str(&fs::read_to_string(
        repository().join(CONTRACT).join("reads.json"),
    )?)?;
    let paths: Vec<String> = listed
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|read| read.get("path").and_then(Value::as_str))
        .map(|path| format!("GET {path}?…"))
        .collect();
    let spec = spec_with(&page(&paths.join("   ")))?;
    let spec_path = spec.path().to_string_lossy().into_owned();
    let said = run(&words(&["reads", "--spec", &spec_path]), &repository())?;
    assert!(said.contains(&format!("each of the {} reads", paths.len())));

    let fewer = spec_with(&page(
        &paths.iter().skip(2).cloned().collect::<Vec<_>>().join("\n"),
    ))?;
    let said = refused_with(
        &repository(),
        &["reads", "--spec", &fewer.path().to_string_lossy()],
    );
    assert!(said.contains("does not name them"), "{said}");
    let more = spec_with(&page(&format!("{}\nGET /api/new-read", paths.join("\n"))))?;
    let said = refused_with(
        &repository(),
        &["reads", "--spec", &more.path().to_string_lossy()],
    );
    assert!(said.contains("holds no read for them: /api/new-read"));
    let none = spec_with(&page("nothing fenced here"))?;
    assert!(
        refused_with(
            &repository(),
            &["reads", "--spec", &none.path().to_string_lossy()]
        )
        .contains("fewer than the 25")
    );
    let headless = spec_with("# Contract\n")?;
    assert!(
        refused_with(
            &repository(),
            &["reads", "--spec", &headless.path().to_string_lossy()]
        )
        .contains("has no `## Reading` heading")
    );
    let unindexed = edited(remove("index.json", "", "reads"))?;
    assert!(
        refused_with(unindexed.path(), &["reads", "--spec", &spec_path])
            .contains("names no file for the reads")
    );
    assert!(
        refused_with(&repository(), &["reads", "--spec", "/nowhere"]).contains("could not be read")
    );
    Ok(())
}

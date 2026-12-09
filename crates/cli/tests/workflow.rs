use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};

fn cli(directory: &Path, args: &[&str], input: Option<&Value>) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_radrust"))
        .current_dir(directory)
        .args(args)
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    if let Some(input) = input {
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.to_string().as_bytes())
            .unwrap();
    }
    child.wait_with_output().unwrap()
}

fn result(output: Output) -> Value {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let response: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(response["version"], 1);
    response["result"].clone()
}

#[test]
fn scaffold_creates_a_cargo_project_and_preserves_existing_files() {
    let workspace = tempfile::tempdir().unwrap();
    let directory = workspace.path();
    let result_path = result(cli(
        directory,
        &["scaffold", "demo", "--name", "My Form"],
        None,
    ));
    assert_eq!(
        result_path["form"],
        "demo/main.radform.json".replace('/', std::path::MAIN_SEPARATOR_STR)
    );
    let project = result(cli(directory, &["inspect", "demo/main.radform.json"], None));
    assert_eq!(
        project["project"]["forms"][0]["controls"][0]["id"],
        "welcome"
    );
    assert!(
        std::fs::read_to_string(directory.join("demo/Cargo.toml"))
            .unwrap()
            .contains("rad-my-form")
    );

    std::fs::create_dir_all(directory.join("existing/src")).unwrap();
    std::fs::write(directory.join("existing/src/main.rs"), "existing code").unwrap();
    let conflict = cli(
        directory,
        &["scaffold", "existing", "--name", "My Form"],
        None,
    );
    assert!(!conflict.status.success());
    assert!(!directory.join("existing/Cargo.toml").exists());
    assert!(!directory.join("existing/main.radform.json").exists());
    assert_eq!(
        std::fs::read_to_string(directory.join("existing/src/main.rs")).unwrap(),
        "existing code"
    );
}

#[test]
fn a_terminal_agent_can_review_apply_and_export_without_a_desktop() {
    let workspace = tempfile::tempdir().unwrap();
    let directory = workspace.path();
    let project = "contact.radform.json";
    assert!(
        result(cli(directory, &["schema"], None))["proposal"]["properties"]["base_revision"]
            .is_object()
    );

    let initialized = result(cli(
        directory,
        &["init", project, "--name", "Contact"],
        None,
    ));
    let before = std::fs::read(directory.join(project)).unwrap();
    let proposal = json!({
        "version": 1,
        "base_revision": initialized["revision"],
        "description": "Add a save button",
        "actions": [{
            "action": "add_control",
            "form_id": "main",
            "control": {
                "id": "save",
                "kind": "button",
                "text": "Save \"draft\" – Δ",
                "bounds": {"x": 12, "y": 20, "width": 90, "height": 15},
                "handler": "contact::save"
            }
        }]
    });
    let reviewed = result(cli(
        directory,
        &["review", project, "--proposal", "-"],
        Some(&proposal),
    ));
    assert_eq!(std::fs::read(directory.join(project)).unwrap(), before);
    assert_eq!(reviewed["before"], initialized["project"]);
    assert_eq!(reviewed["after"]["forms"][0]["controls"][0]["id"], "save");

    let evaluated = result(cli(
        directory,
        &["evaluate"],
        Some(&json!({
            "project_source": String::from_utf8(before.clone()).unwrap(),
            "proposal_source": proposal.to_string(),
        })),
    ));
    assert_eq!(evaluated, reviewed);
    assert_eq!(std::fs::read(directory.join(project)).unwrap(), before);

    let applied = result(cli(
        directory,
        &["apply", project, "--proposal", "-"],
        Some(&proposal),
    ));
    assert_eq!(applied, reviewed);
    let inspected = result(cli(directory, &["inspect", project], None));
    assert_eq!(inspected["project"], reviewed["after"]);
    assert_eq!(inspected["revision"], reviewed["revision"]);

    let after = std::fs::read(directory.join(project)).unwrap();
    let stale = cli(
        directory,
        &["apply", project, "--proposal", "-"],
        Some(&proposal),
    );
    assert_eq!(stale.status.code(), Some(3));
    let error: Value = serde_json::from_slice(&stale.stderr).unwrap();
    assert_eq!(error["error"]["code"], "revision_conflict");
    assert_eq!(std::fs::read(directory.join(project)).unwrap(), after);

    let exported = result(cli(directory, &["export-win32", project], None));
    let rc = exported["resource"].as_str().unwrap();
    assert!(rc.contains("DIALOGEX"));
    assert!(rc.contains("CONTROL \"Save \"\"draft\"\" – Δ\", 1000, \"BUTTON\""));
}

#[test]
fn invalid_batches_and_duplicate_initialization_leave_the_project_intact() {
    let workspace = tempfile::tempdir().unwrap();
    let directory = workspace.path();
    let project = "form.radform.json";
    let initialized = result(cli(
        directory,
        &["init", project, "--name", "Original"],
        None,
    ));
    let before = std::fs::read(directory.join(project)).unwrap();
    let invalid = json!({
        "version": 1,
        "base_revision": initialized["revision"],
        "description": "Resize the form and add an invalid control",
        "actions": [
            {"action": "set_form", "form_id": "main", "title": "Renamed", "width": 250, "height": 150},
            {"action": "add_control", "form_id": "main", "control": {
                "id": "oversized", "kind": "label", "text": "Oversized",
                "bounds": {"x": 20, "y": 5, "width": 250, "height": 12}
            }}
        ]
    });
    let error = cli(
        directory,
        &["apply", project, "--proposal", "-"],
        Some(&invalid),
    );
    assert_eq!(error.status.code(), Some(1));
    let response: Value = serde_json::from_slice(&error.stderr).unwrap();
    assert_eq!(response["error"]["code"], "invalid_project_or_proposal");
    assert_eq!(std::fs::read(directory.join(project)).unwrap(), before);

    let duplicate = cli(directory, &["init", project, "--name", "Replacement"], None);
    assert_eq!(duplicate.status.code(), Some(1));
    assert_eq!(std::fs::read(directory.join(project)).unwrap(), before);
}

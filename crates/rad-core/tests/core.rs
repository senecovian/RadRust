use rad_core::{codegen, components::palette, design, document::Document, model::Form, project::*, source};
use std::{fs, path::PathBuf};

const FIXTURE: &str = include_str!("fixtures/button_form.rad.json");

const BODY: &str = "let name = ui.name_input.value();\r\n    let message = format!(\"Hello, {}!\", name.trim());\r\n    ui.greeting.set_label(&message);";

fn temp(tag: &str) -> PathBuf {
    let d = std::env::var_os(format!("RAD_{}", tag.to_uppercase())).map(PathBuf::from).unwrap_or_else(|| std::env::temp_dir().join(format!("radrust {tag} Δοκιμή {}", std::process::id())));
    let _ = fs::remove_dir_all(&d);
    d
}

#[test]
fn fixture_round_trips_and_rejects_bad_input() {
    let f = Form::parse(FIXTURE).unwrap();
    assert_eq!(Form::parse(&f.to_json()).unwrap(), f);
    assert!(Form::parse(&FIXTURE.replace("\"greet_button\"", "\"fn\"")).is_err());
    assert!(Form::parse(&FIXTURE.replace("\"children\": []", "\"children\": [\"button-1\"]")).is_err());
    assert!(Form::parse(&FIXTURE.replace("\"schemaVersion\": 1", "\"schemaVersion\": 2")).unwrap_err().contains("read-only"));
    assert!(Form::parse("{\n  oops").unwrap_err().starts_with("line 2"));
}

#[test]
fn undo_redo_and_invalid_edit() {
    let start = Form::new("MainForm", "t");
    let mut d = Document::new(start.clone());
    let root = d.form.root.clone();
    let a = d.add("wx.button", &root, (8, 8)).unwrap();
    let b = d.add("wx.textctrl", &root, (8, 80)).unwrap();
    d.move_by(&[a.clone()], 16, 16, true).unwrap();
    let end = d.form.clone();
    assert!(d.rename(&b, "button_1").is_err());
    assert_eq!(d.form, end);
    while d.undo() {}
    assert_eq!(d.form, start);
    while d.redo() {}
    assert_eq!(d.form, end);
}

#[test]
fn anchors_have_no_drift() {
    let a = vec!["right".to_string(), "top".to_string()];
    assert_eq!(design::anchored([496, 8, 104, 32], &a, 176, 0), [672, 8, 104, 32]);
    assert_eq!(design::anchored([496, 8, 104, 32], &a, 0, 0), [496, 8, 104, 32]);
}

#[test]
fn handler_insert_preserves_text_and_rename_updates_ui_refs() {
    let f = Form::parse(FIXTURE).unwrap();
    let src = "// mine\r\nfn helper() { let s = \"ui.name_input\"; }\r\n";
    let (out, at, added) = source::insert_handler(src, "MainForm", &f.handlers[0]).unwrap();
    assert!(out.starts_with(src) && !added.replace("\r\n", "").contains('\n'));
    assert_eq!(source::insert_handler(&out, "MainForm", &f.handlers[0]).unwrap().1, at);
    let (renamed, n) = source::rename_field("fn a(){ ui.name_input.value(); format!(\"{}\", ui.name_input.value()); }", "name_input", "who").unwrap();
    assert_eq!(n, 2, "{renamed}");
}

#[test]
fn greeter_project_is_stable() {
    let dir = temp("greeter");
    let mut p = Project::create(&dir, "Greeter").unwrap();
    let mut d = Document::new(p.load_form("MainForm").unwrap());
    let root = d.form.root.clone();
    for (kind, name, y) in [("wx.statictext", "greeting", 24), ("wx.textctrl", "name_input", 56), ("wx.button", "greet_button", 96)] {
        let id = d.add(kind, &root, (24, y)).unwrap();
        d.rename(&id, name).unwrap();
        if kind != "wx.textctrl" {
            d.set_prop(&[id.clone()], "label", if name == "greeting" { "Name:".into() } else { "Greet".into() }).unwrap();
        }
    }
    let button = d.form.by_name("greet_button").unwrap().id.clone();
    let symbol = d.bind_event(&button, "click").unwrap();
    assert_eq!(symbol, "greet_button_click");
    let user = p.read(&user_path("MainForm")).unwrap().replace('\n', "\r\n");
    fs::write(dir.join(user_path("MainForm")), &user).unwrap();
    let user = p.read(&user_path("MainForm")).unwrap();
    let (mut code, at, _) = source::insert_handler(&user, "MainForm", &d.form.handlers[0]).unwrap();
    code.insert_str(at, BODY);
    p.save(&[&d.form], &[(&user_path("MainForm"), &code)]).unwrap();
    assert!(p.regenerate().unwrap().is_empty());
    assert!(p.drift().unwrap().is_empty());
    assert_eq!(fs::read_to_string(dir.join(user_path("MainForm"))).unwrap(), code);
    fs::write(dir.join(user_path("MainForm")), "fn x(){}").unwrap();
    assert!(p.save(&[&d.form], &[(&user_path("MainForm"), "fn y(){}")]).is_err());
    fs::write(dir.join(user_path("MainForm")), &code).unwrap();
    assert!(codegen::form_module(&d.form).unwrap().map.iter().any(|m| m.1 == button));
}

#[test]
fn every_component_generates() {
    let dir = temp("palette");
    let mut p = Project::create(&dir, "Palette").unwrap();
    let mut d = Document::new(p.load_form("MainForm").unwrap());
    let root = d.form.root.clone();
    let mut handlers = String::new();
    for (i, c) in rad_core::components::palette().enumerate() {
        let id = d.add(c.kind, &root, (8 + (i as i32 % 3) * 208, (i as i32 / 3) * 40)).unwrap();
        if c.kind == "wx.panel" {
            let child = d.add("wx.button", &id, (0, 0)).unwrap();
            d.add("wx.textctrl", &id, (0, 40)).unwrap();
            d.set_layout(&id, "vbox").unwrap();
            d.bind_event(&child, "click").unwrap();
        }
        for e in c.events {
            d.bind_event(&id, e.name).unwrap();
        }
    }
    for h in &d.form.handlers {
        handlers = source::insert_handler(if handlers.is_empty() { "" } else { &handlers }, "MainForm", h).unwrap().0;
    }
    let code = user_module("MainForm") + &handlers;
    let second = p.add_form("AboutDialog").unwrap();
    p.save(&[&d.form, &second], &[(&user_path("MainForm"), &code)]).unwrap();
}

#[test]
fn agent_edits_are_atomic() {
    let dir = temp("agent");
    let mut p = Project::create(&dir, "Agent").unwrap();
    let ops = serde_json::json!([
        {"op": "add", "kind": "wx.textctrl", "name": "name_input", "bounds": [24, 24, 200, 28]},
        {"op": "add", "kind": "wx.button", "name": "greet", "props": {"label": "Greet"}},
        {"op": "bind", "target": "greet", "event": "click"}
    ]);
    let out = rad_core::agent::apply(&mut p, "MainForm", &ops).unwrap();
    assert_eq!(out["results"][2]["handler"], "greet_click");
    let before = fs::read(dir.join("forms/main_form.rad.json")).unwrap();
    let bad = serde_json::json!([{"op": "remove", "target": "greet"}, {"op": "set", "target": "nobody"}]);
    assert!(rad_core::agent::apply(&mut p, "MainForm", &bad).is_err());
    assert_eq!(fs::read(dir.join("forms/main_form.rad.json")).unwrap(), before);
    assert!(rad_core::agent::show(&mut p, "MainForm").unwrap().to_string().contains("greet_click"));
    assert!(p.drift().unwrap().is_empty());
}

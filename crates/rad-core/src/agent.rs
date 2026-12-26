use crate::components::{self, Ty};
use crate::document::Document;
use crate::model::{Form, Node};
use crate::project::{Project, form_path, user_path};
use crate::{Result, design, source};
use serde_json::{Map, Value, json};

fn kind_of(t: Ty) -> Value {
    match t {
        Ty::Text => json!("string"),
        Ty::Color => json!("#RRGGBB"),
        Ty::Bool => json!("bool"),
        Ty::Int(a, b) => json!({"int": [a, b]}),
        Ty::List => json!("string[]"),
        Ty::Size => json!("[width,height]"),
    }
}

pub fn components(kind: Option<&str>) -> Result<Value> {
    let describe = |c: &components::Component| json!({
        "kind": c.kind, "label": c.label, "container": c.container, "visual": c.visual, "defaultSize": c.size,
        "props": c.all_props().map(|p| (p.name.to_string(), json!({"type": kind_of(p.ty), "default": p.default, "help": p.help}))).collect::<Map<_, _>>(),
        "events": c.events.iter().map(|e| e.name).collect::<Vec<_>>(),
    });
    match kind {
        Some(k) => components::find(k).map(describe).ok_or_else(|| format!("unknown component {k}; run `components` for the list")),
        None => Ok(components::COMPONENTS.iter().map(|c| json!({"kind": c.kind, "label": c.label, "events": c.events.iter().map(|e| e.name).collect::<Vec<_>>()})).collect()),
    }
}

fn tree(form: &Form, id: &str) -> Value {
    let Some(n) = form.node(id) else { return Value::Null };
    let events: Map<String, Value> = n.events.iter().filter_map(|(e, h)| form.handler(h).map(|h| (e.clone(), json!(h.symbol)))).collect();
    let mut out = json!({"name": n.name, "kind": n.kind, "props": n.props});
    if let Some(p) = &n.placement {
        out["bounds"] = json!(p.bounds_dip);
    }
    if let Some(l) = &n.layout {
        out["layout"] = json!(l.kind);
    }
    if !events.is_empty() {
        out["events"] = events.into();
    }
    if !n.children.is_empty() {
        out["children"] = n.children.iter().map(|c| tree(form, c)).collect();
    }
    out
}

pub fn forms(project: &Project) -> Value {
    json!({"forms": project.meta.forms, "startup": project.meta.startup})
}

pub fn show(project: &mut Project, name: &str) -> Result<Value> {
    let form = project.load_form(name)?;
    let (w, h) = design::client_size(&form);
    Ok(json!({"form": name, "file": form_path(name), "code": user_path(name), "clientSize": [w, h], "root": tree(&form, &form.root)}))
}

fn id_of(form: &Form, name: &str) -> Result<String> {
    form.nodes.iter().find(|n| n.name == name || n.id == name).map(|n: &Node| n.id.clone()).ok_or_else(|| format!("no component named {name}"))
}

fn arg<'a>(op: &'a Value, key: &str) -> Result<&'a str> {
    op[key].as_str().ok_or_else(|| format!("\"{key}\" (string) is required"))
}

fn rect(v: &Value) -> Result<design::Rect> {
    serde_json::from_value(v.clone()).map_err(|_| "\"bounds\" must be [x,y,width,height]".into())
}

fn step(doc: &mut Document, code: &mut String, form_name: &str, op: &Value) -> Result<Value> {
    let verb = arg(op, "op")?;
    let target = |doc: &Document| match op["target"].as_str() {
        Some(t) => id_of(&doc.form, t),
        None => Err("\"target\" (component name) is required".into()),
    };
    let props = |doc: &mut Document, id: &str| -> Result<()> {
        for (k, v) in op["props"].as_object().into_iter().flatten() {
            doc.set_prop(&[id.to_string()], k, v.clone())?;
        }
        Ok(())
    };
    let rename = |doc: &mut Document, code: &mut String, id: &str, to: &str| -> Result<()> {
        let old = doc.form.node(id).map(|n| n.name.clone()).ok_or("missing component")?;
        if old != to {
            doc.rename(id, to)?;
            if code.contains(&old) {
                *code = source::rename_field(code, &old, to)?.0;
            }
        }
        Ok(())
    };
    let name_of = |doc: &Document, id: &str| doc.form.node(id).map(|n| n.name.clone()).unwrap_or_default();
    match verb {
        "add" => {
            let parent = id_of(&doc.form, op["parent"].as_str().unwrap_or(&doc.form.root.clone()))?;
            let id = doc.add(arg(op, "kind")?, &parent, (0, 0))?;
            if let Some(n) = op["name"].as_str() {
                rename(doc, code, &id, n)?;
                if op["props"]["label"].is_null() && doc.form.node(&id).is_some_and(|x| x.props.contains_key("label")) {
                    doc.set_prop(std::slice::from_ref(&id), "label", json!(n))?;
                }
            }
            if !op["bounds"].is_null() {
                doc.set_bounds(&id, rect(&op["bounds"])?)?;
            }
            props(doc, &id)?;
            Ok(json!({"op": verb, "name": name_of(doc, &id)}))
        }
        "set" => {
            let id = target(doc)?;
            props(doc, &id)?;
            if !op["bounds"].is_null() {
                doc.set_bounds(&id, rect(&op["bounds"])?)?;
            }
            Ok(json!({"op": verb, "name": name_of(doc, &id)}))
        }
        "rename" => {
            let id = target(doc)?;
            rename(doc, code, &id, arg(op, "name")?)?;
            Ok(json!({"op": verb, "name": name_of(doc, &id)}))
        }
        "remove" => {
            let id = target(doc)?;
            doc.remove(&[id])?;
            Ok(json!({"op": verb}))
        }
        "layout" => {
            let id = target(doc)?;
            doc.set_layout(&id, arg(op, "kind")?)?;
            Ok(json!({"op": verb}))
        }
        "reparent" => {
            let id = target(doc)?;
            let parent = id_of(&doc.form, arg(op, "parent")?)?;
            doc.reparent(&id, &parent, op["index"].as_u64().map_or(usize::MAX, |i| i as usize))?;
            Ok(json!({"op": verb}))
        }
        "bind" => {
            let id = target(doc)?;
            let event = arg(op, "event")?;
            let bound = doc.form.node(&id).and_then(|n| n.events.get(event)).cloned();
            if bound.is_none() {
                doc.bind_event(&id, event)?;
            }
            let handler = doc.form.node(&id).and_then(|n| n.events.get(event)).and_then(|h| doc.form.handler(h)).cloned().ok_or("binding failed")?;
            if source::find_handler(code, &handler.symbol)?.is_none() {
                *code = source::insert_handler(code, form_name, &handler)?.0;
            }
            let line = code.lines().position(|l| l.contains(&format!("fn {}(", handler.symbol))).map_or(1, |i| i + 1);
            Ok(json!({"op": verb, "handler": handler.symbol, "file": user_path(form_name), "line": line}))
        }
        "unbind" => {
            let id = target(doc)?;
            doc.unbind_event(&id, arg(op, "event")?)?;
            Ok(json!({"op": verb}))
        }
        _ => Err(format!("unknown op {verb}; use add, set, rename, remove, layout, reparent, bind or unbind")),
    }
}

pub fn apply(project: &mut Project, name: &str, ops: &Value) -> Result<Value> {
    let mut doc = Document::new(project.load_form(name)?);
    let original = project.read(&user_path(name))?;
    let mut code = original.clone();
    let list = ops.as_array().ok_or("operations must be a JSON array")?;
    let results = list.iter().enumerate().map(|(i, op)| step(&mut doc, &mut code, name, op).map_err(|e| format!("operation {i}: {e}"))).collect::<Result<Vec<_>>>()?;
    doc.form.validate()?;
    let path = user_path(name);
    let sources: Vec<(&str, &str)> = if code == original { vec![] } else { vec![(&path, &code)] };
    let written = project.save(&[&doc.form], &sources)?;
    Ok(json!({"results": results, "written": written}))
}

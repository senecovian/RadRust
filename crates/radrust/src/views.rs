use crate::{App, Views};
use rad_core::{components::{self, Ty}, design, document::Document, model::Node};
use serde_json::Value;
use wxdragon::prelude::*;
use wxdragon::widgets::property_grid::Property;

fn show(v: Option<&Value>, default: &str, ty: Ty) -> String {
    match v {
        None => default.into(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(a)) => a.iter().map(|x| x.as_str().map_or_else(|| x.to_string(), str::to_string)).collect::<Vec<_>>().join(if ty == Ty::Size { ", " } else { "|" }),
        Some(v) => v.to_string(),
    }
}

fn rows(doc: &Document, ids: &[String]) -> Vec<(String, String, String, Option<Ty>)> {
    let nodes: Vec<&Node> = ids.iter().filter_map(|i| doc.form.node(i)).collect();
    let Some(first) = nodes.first() else { return vec![] };
    let mut out = vec![];
    let same = |f: &dyn Fn(&Node) -> String| {
        let v = f(first);
        if nodes.iter().all(|n| f(n) == v) { v } else { String::new() }
    };
    if nodes.len() == 1 {
        out.push(("#name".into(), "(Name)".into(), first.name.clone(), Some(Ty::Text)));
    }
    let Some(d) = components::find(&first.kind) else { return out };
    for p in d.all_props() {
        if nodes.iter().all(|n| components::find(&n.kind).is_some_and(|c| c.prop(p.name).is_some())) {
            let value = same(&|n| show(n.props.get(p.name), p.default, p.ty));
            let label = if nodes.iter().any(|n| n.props.contains_key(p.name)) { format!("• {}", p.name) } else { p.name.to_string() };
            out.push((p.name.into(), label, value, Some(p.ty)));
        }
    }
    if nodes.len() == 1 && d.container {
        out.push(("#layout".into(), "layout".into(), design::layout_kind(first).into(), Some(Ty::Text)));
    }
    let parents: Vec<&str> = nodes.iter().map(|n| doc.form.parent_of(&n.id).map_or("", design::layout_kind)).collect();
    let place = |n: &Node| n.placement.clone().unwrap_or_default();
    if parents.iter().all(|p| *p == "absolute") {
        for (i, k) in ["left", "top", "width", "height"].iter().enumerate() {
            out.push((format!("#b{i}"), k.to_string(), same(&|n| place(n).bounds_dip[i].to_string()), Some(Ty::Int(0, 8192))));
        }
        for a in ["left", "top", "right", "bottom"] {
            out.push((format!("#a{a}"), format!("anchor {a}"), same(&|n| place(n).anchors.iter().any(|x| x == a).to_string()), Some(Ty::Bool)));
        }
    } else if parents.iter().all(|p| !p.is_empty() && *p != "absolute") {
        out.push(("#proportion".into(), "proportion".into(), same(&|n| place(n).proportion.to_string()), Some(Ty::Int(0, 100))));
        out.push(("#expand".into(), "expand".into(), same(&|n| place(n).expand.to_string()), Some(Ty::Bool)));
        out.push(("#border".into(), "border".into(), same(&|n| place(n).border.to_string()), Some(Ty::Int(0, 200))));
    }
    out
}

pub fn refresh(app: &App, v: &Views) {
    app.syncing.set(true);
    let st = app.st.borrow();
    let doc = st.active_form().and_then(|n| st.docs.get(&n));
    v.structure.delete_all_items();
    v.grid.clear();
    v.events.clear();
    v.selector.set_label("");
    if let Some(doc) = doc {
        let form = &doc.form;
        let filter = v.structure_filter.get_value().to_lowercase();
        let visible = |id: &str| filter.is_empty() || form.subtree(id).iter().any(|i| form.node(i).is_some_and(|n| n.name.to_lowercase().contains(&filter)));
        let text = |n: &Node| format!("{}{}: {}", n.name, if n.extra.contains_key("locked") { " 🔒" } else { "" }, components::find(&n.kind).map_or("missing component", |d| d.label));
        if let Some(root) = form.node(&form.root)
            && let Some(item) = v.structure.add_root_with_data(&text(root), root.id.clone(), None, None)
        {
            if st.selection.contains(&root.id) {
                v.structure.select_item(&item);
            }
            let mut stack = vec![(root, item)];
            while let Some((n, parent)) = stack.pop() {
                for c in n.children.iter().filter_map(|c| form.node(c)).filter(|c| visible(&c.id)) {
                    if let Some(item) = v.structure.append_item_with_data(&parent, &text(c), c.id.clone(), None, None) {
                        if st.selection.first() == Some(&c.id) {
                            v.structure.select_item(&item);
                        }
                        stack.push((c, item));
                    }
                }
            }
            v.structure.expand_all();
        }
        let nodes: Vec<&Node> = st.selection.iter().filter_map(|i| form.node(i)).collect();
        if let [one] = nodes[..] {
            let d = components::find(&one.kind);
            v.selector.set_label(&format!("{}  —  {}", one.name, d.map_or(one.kind.as_str(), |d| d.label)));
            for event in d.map_or(&[][..], |d| d.events) {
                let event = event.name;
                let symbol = one.events.get(event).and_then(|h| form.handler(h)).map_or("", |h| &h.symbol);
                v.events.append(&format!("{event}: {symbol}"));
            }
        } else {
            v.selector.set_label(&format!("{} components", nodes.len()));
        }
        let q = v.prop_filter.get_value().to_lowercase();
        for (name, label, value, ty) in rows(doc, &st.selection) {
            if !q.is_empty() && !label.to_lowercase().contains(&q) {
                continue;
            }
            let layouts = ["absolute", "vbox", "hbox", "grid"];
            v.grid.append(match ty {
                _ if name == "#layout" => Property::enumeration(&label, &name, layouts.iter().enumerate().map(|(i, l)| wxdragon::widgets::property_grid::PropertyChoice::new(*l, i as i32)), layouts.iter().position(|l| *l == value).unwrap_or(0) as i32),
                Some(Ty::Bool) if !value.is_empty() => Property::boolean(&label, &name, value == "true"),
                _ => Property::string(&label, &name, value),
            });
            let help = components::COMPONENTS.iter().flat_map(|c| c.all_props()).find(|p| p.name == name).map_or_else(|| format!("{ty:?}"), |p| p.help.into());
            v.grid.set_help_string(&name, &help);
        }
        v.grid.set_splitter_position(v.grid.from_dip_int(110), 0);
    }
    app.syncing.set(false);
}

impl App {
    pub fn property_changed(&self, name: &str, value: &str) {
        let ids = self.st.borrow().selection.clone();
        let Some(first) = ids.first().cloned() else { return };
        let Some(node) = self.with_doc(|d| d.form.node(&first).cloned()).flatten() else { return };
        if name == "#name" {
            self.rename(&first, value);
        } else if name == "#layout" {
            self.edit(|d| d.set_layout(&first, value.trim()));
        } else if let Some(key) = name.strip_prefix('#') {
            self.edit(|d| {
                d.apply(|f| {
                    for id in &ids {
                        let p = f.node_mut(id).ok_or("missing")?.placement.get_or_insert_default();
                        let num = |a, b| Ty::Int(a, b).parse(value).map(|v| v.as_i64().unwrap_or(0) as i32);
                        let yes = Ty::Bool.parse(value)?.as_bool().unwrap_or(false);
                        match key {
                            "proportion" => p.proportion = num(0, 100)?,
                            "border" => p.border = num(0, 200)?,
                            "expand" => p.expand = yes,
                            k if k.starts_with('a') => {
                                p.anchors.retain(|a| a != &k[1..]);
                                if yes {
                                    p.anchors.push(k[1..].into());
                                }
                            }
                            k => p.bounds_dip[k[1..].parse::<usize>().unwrap_or(0).min(3)] = num(0, 8192)?,
                        }
                    }
                    Ok(())
                })
            });
        } else if let Some(p) = components::find(&node.kind).and_then(|d| d.prop(name)) {
            if value.is_empty() && p.ty != Ty::Text && p.ty != Ty::List {
                self.edit(|d| d.reset_prop(&ids, name));
            } else {
                match p.ty.parse(value) {
                    Ok(v) => {
                        self.edit(|d| d.set_prop(&ids, name, v));
                    }
                    Err(e) => self.status(&format!("{name}: {e}")),
                }
            }
        }
        self.st.borrow_mut().stale = true;
    }
}

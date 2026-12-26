use crate::{Result, components, design, model::*};
use serde_json::Value;

#[derive(Clone, Debug)]
pub struct Document {
    pub form: Form,
    undo: Vec<Form>,
    redo: Vec<Form>,
    saved: Form,
    pub revision: u64,
}

fn place(f: &mut Form, d: &components::Component, parent: &str, at: (i32, i32)) -> Result<String> {
    let mut n = Node { id: new_id(d.stem), kind: d.kind.into(), name: f.unique_name(d.stem), ..Default::default() };
    if d.prop("label").is_some() {
        n.props.insert("label".into(), n.name.clone().into());
    }
    if d.prop("items").is_some() {
        let sample: &[&str] = match d.kind {
            "wx.menubar" => &["&File/E&xit\tAlt+F4", "&Help/&About"],
            "wx.toolbar" => &["new", "open", "save"],
            "wx.treectrl" => &["Root", "Root/Child"],
            "wx.listctrl" => &["Name", "Value"],
            _ => &["Item 1", "Item 2"],
        };
        n.props.insert("items".into(), serde_json::json!(sample));
    }
    if d.kind == "wx.page" {
        n.props.insert("title".into(), n.name.clone().into());
    }
    n.placement = Some(Placement { bounds_dip: [at.0.max(0), at.1.max(0), d.size.0, d.size.1], ..Default::default() });
    if d.container {
        n.layout = Some(Layout { kind: "absolute".into() });
    }
    let id = n.id.clone();
    f.node_mut(parent).filter(|p| components::find(&p.kind).is_some_and(|c| c.container)).ok_or("target cannot contain components")?.children.push(id.clone());
    f.nodes.push(n);
    Ok(id)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Align {
    Left,
    Right,
    Top,
    Bottom,
    CenterH,
    CenterV,
    SameSize,
}

impl Document {
    pub fn new(form: Form) -> Self {
        Self { saved: form.clone(), form, undo: vec![], redo: vec![], revision: 0 }
    }

    pub fn dirty(&self) -> bool {
        self.form != self.saved
    }

    pub fn mark_saved(&mut self) {
        self.saved = self.form.clone();
    }

    pub fn apply<T>(&mut self, op: impl FnOnce(&mut Form) -> Result<T>) -> Result<T> {
        let mut next = self.form.clone();
        let out = op(&mut next)?;
        if next != self.form {
            next.validate()?;
            self.undo.push(std::mem::replace(&mut self.form, next));
            self.undo.drain(..self.undo.len().saturating_sub(200));
            self.redo.clear();
            self.revision += 1;
        }
        Ok(out)
    }

    fn travel(&mut self, back: bool) -> bool {
        let (from, to) = if back { (&mut self.undo, &mut self.redo) } else { (&mut self.redo, &mut self.undo) };
        let Some(f) = from.pop() else { return false };
        to.push(std::mem::replace(&mut self.form, f));
        self.revision += 1;
        true
    }

    pub fn undo(&mut self) -> bool {
        self.travel(true)
    }

    pub fn redo(&mut self) -> bool {
        self.travel(false)
    }

    pub fn add(&mut self, kind: &str, parent: &str, at: (i32, i32)) -> Result<String> {
        let d = components::find(kind).filter(|d| d.kind != "wx.frame").ok_or_else(|| format!("cannot place {kind}"))?;
        self.apply(|f| {
            let target = f.node(parent).ok_or("no such parent")?;
            let parent = match (target.kind.as_str(), kind) {
                ("wx.notebook", "wx.page") => parent.to_string(),
                ("wx.notebook", _) => {
                    let shown = target.props.get("selection").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                    target.children.get(shown).or(target.children.last()).cloned().ok_or("add a page to the notebook first")?
                }
                _ if kind == "wx.page" => return Err("pages belong to a notebook".into()),
                _ => parent.to_string(),
            };
            let parent = if d.visual { parent } else { f.root.clone() };
            let id = place(f, d, &parent, at)?;
            let pages: &[&str] = match kind {
                "wx.notebook" => &["wx.page", "wx.page"],
                "wx.splitter" => &["wx.panel", "wx.panel"],
                _ => &[],
            };
            for child in pages {
                let c = components::find(child).ok_or("missing component")?;
                place(f, c, &id, (0, 0))?;
            }
            Ok(id)
        })
    }

    pub fn remove(&mut self, ids: &[String]) -> Result<()> {
        self.apply(|f| {
            let gone: Vec<String> = ids.iter().filter(|i| **i != f.root).flat_map(|i| f.subtree(i)).collect();
            for n in &mut f.nodes {
                n.children.retain(|c| !gone.contains(c));
            }
            f.nodes.retain(|n| !gone.contains(&n.id));
            let used: Vec<String> = f.nodes.iter().flat_map(|n| n.events.values().cloned()).collect();
            f.handlers.retain(|h| used.contains(&h.id));
            Ok(())
        })
    }

    pub fn top_level(&self, ids: &[String]) -> Vec<String> {
        ids.iter().filter(|i| **i != self.form.root && !ids.iter().any(|j| j != *i && self.form.subtree(j).contains(i))).cloned().collect()
    }

    pub fn move_by(&mut self, ids: &[String], dx: i32, dy: i32, snapping: bool) -> Result<()> {
        let ids = self.top_level(ids);
        self.apply(|f| {
            for id in &ids {
                if let Some(p) = f.node_mut(id).and_then(|n| n.placement.as_mut()) {
                    let b = &mut p.bounds_dip;
                    b[0] = design::snap(b[0] + dx, snapping).max(0);
                    b[1] = design::snap(b[1] + dy, snapping).max(0);
                }
            }
            Ok(())
        })
    }

    pub fn set_bounds(&mut self, id: &str, r: design::Rect) -> Result<()> {
        self.apply(|f| {
            if id == f.root {
                f.node_mut(id).ok_or("no root")?.props.insert("clientSizeDip".into(), serde_json::json!([r[2].max(64), r[3].max(48)]));
            } else {
                f.node_mut(id).ok_or("no such component")?.placement.get_or_insert_default().bounds_dip = r;
            }
            Ok(())
        })
    }

    pub fn set_prop(&mut self, ids: &[String], key: &str, value: Value) -> Result<()> {
        self.apply(|f| {
            for id in ids {
                let n = f.node_mut(id).ok_or("no such component")?;
                let d = components::find(&n.kind).ok_or("unknown component")?;
                d.prop(key).ok_or_else(|| format!("{} has no property {key}", n.name))?.ty.check(&value)?;
                n.props.insert(key.into(), value.clone());
            }
            Ok(())
        })
    }

    pub fn reset_prop(&mut self, ids: &[String], key: &str) -> Result<()> {
        self.apply(|f| {
            for id in ids {
                f.node_mut(id).ok_or("no such component")?.props.remove(key);
            }
            Ok(())
        })
    }

    pub fn rename(&mut self, id: &str, name: &str) -> Result<()> {
        check_ident(name)?;
        self.apply(|f| {
            f.node_mut(id).ok_or("no such component")?.name = name.into();
            Ok(())
        })
    }

    pub fn set_layout(&mut self, id: &str, kind: &str) -> Result<()> {
        if !["absolute", "vbox", "hbox", "grid"].contains(&kind) {
            return Err("layout must be absolute, vbox, hbox or grid".into());
        }
        let measured = design::bounds(&self.form);
        let origin = measured.iter().find(|(i, _)| i == id).map(|(_, r)| (r[0], r[1])).ok_or("no such component")?;
        self.apply(|f| {
            let n = f.node_mut(id).ok_or("no such component")?;
            let was = n.layout.replace(Layout { kind: kind.into() });
            if kind == "absolute" && was.is_some_and(|w| w.kind != "absolute") {
                for c in n.children.clone() {
                    if let Some((_, r)) = measured.iter().find(|(i, _)| *i == c) {
                        f.node_mut(&c).ok_or("missing child")?.placement.get_or_insert_default().bounds_dip = [r[0] - origin.0, r[1] - origin.1, r[2], r[3]];
                    }
                }
            }
            Ok(())
        })
    }

    pub fn reparent(&mut self, id: &str, parent: &str, index: usize) -> Result<()> {
        self.apply(|f| {
            if f.subtree(id).iter().any(|i| i == parent) || id == f.root {
                return Err("cannot move a component into itself".into());
            }
            for n in &mut f.nodes {
                n.children.retain(|c| c != id);
            }
            let p = f.node_mut(parent).ok_or("no such parent")?;
            p.children.insert(index.min(p.children.len()), id.into());
            Ok(())
        })
    }

    pub fn reorder(&mut self, id: &str, step: i32) -> Result<()> {
        let Some(p) = self.form.parent_of(id) else { return Ok(()) };
        let i = p.children.iter().position(|c| c == id).unwrap_or(0) as i32;
        let (pid, last) = (p.id.clone(), p.children.len() as i32 - 1);
        self.reparent(id, &pid, (i + step).clamp(0, last.max(0)) as usize)
    }

    pub fn copy(&self, ids: &[String]) -> Vec<Node> {
        self.top_level(ids).iter().flat_map(|i| self.form.subtree(i)).filter_map(|i| self.form.node(&i).cloned()).collect()
    }

    pub fn paste(&mut self, clip: &[Node], parent: &str) -> Result<Vec<String>> {
        self.apply(|f| {
            let map: std::collections::HashMap<&str, String> = clip.iter().map(|n| (n.id.as_str(), new_id("copy"))).collect();
            let nested: Vec<&str> = clip.iter().flat_map(|n| n.children.iter().map(String::as_str)).collect();
            let mut roots = vec![];
            for old in clip {
                let mut n = old.clone();
                n.id = map[old.id.as_str()].clone();
                n.events.clear();
                n.children = old.children.iter().filter_map(|c| map.get(c.as_str()).cloned()).collect();
                if f.by_name(&n.name).is_some() {
                    n.name = f.unique_name(components::find(&n.kind).map_or("item", |d| d.stem));
                }
                if !nested.contains(&old.id.as_str()) {
                    if let Some(p) = &mut n.placement {
                        p.bounds_dip[0] += design::GRID * 2;
                        p.bounds_dip[1] += design::GRID * 2;
                    }
                    roots.push(n.id.clone());
                }
                f.nodes.push(n);
            }
            f.node_mut(parent).ok_or("no such parent")?.children.extend(roots.clone());
            Ok(roots)
        })
    }

    pub fn align(&mut self, ids: &[String], how: Align) -> Result<()> {
        let ids = self.top_level(ids);
        if ids.len() < 2 {
            return Err("select at least two components".into());
        }
        let parent = self.form.parent_of(&ids[0]).map(|p| p.id.clone());
        if ids.iter().any(|i| self.form.parent_of(i).map(|p| p.id.clone()) != parent) {
            return Err("alignment needs components with the same parent".into());
        }
        let first = self.form.node(&ids[0]).and_then(|n| n.placement.clone()).ok_or("no placement")?.bounds_dip;
        self.apply(|f| {
            for id in &ids[1..] {
                let b = &mut f.node_mut(id).ok_or("missing")?.placement.get_or_insert_default().bounds_dip;
                match how {
                    Align::Left => b[0] = first[0],
                    Align::Right => b[0] = first[0] + first[2] - b[2],
                    Align::Top => b[1] = first[1],
                    Align::Bottom => b[1] = first[1] + first[3] - b[3],
                    Align::CenterH => b[0] = first[0] + (first[2] - b[2]) / 2,
                    Align::CenterV => b[1] = first[1] + (first[3] - b[3]) / 2,
                    Align::SameSize => (b[2], b[3]) = (first[2], first[3]),
                }
            }
            Ok(())
        })
    }

    pub fn bind_event(&mut self, id: &str, event: &str) -> Result<String> {
        self.apply(|f| {
            let n = f.node(id).ok_or("no such component")?;
            if let Some(h) = n.events.get(event).and_then(|h| f.handler(h)) {
                return Ok(h.symbol.clone());
            }
            let sig = components::find(&n.kind).and_then(|d| d.signature(event)).ok_or("event not supported")?;
            let stem = format!("{}_{}", n.name, snake(event));
            let symbol = (1..).map(|i| if i == 1 { stem.clone() } else { format!("{stem}_{i}") }).find(|s| f.handlers.iter().all(|h| h.symbol != *s)).unwrap_or_default();
            let hid = new_id("handler");
            f.handlers.push(Handler { id: hid.clone(), symbol: symbol.clone(), signature: sig.into() });
            f.node_mut(id).ok_or("no such component")?.events.insert(event.into(), hid);
            Ok(symbol)
        })
    }

    pub fn unbind_event(&mut self, id: &str, event: &str) -> Result<()> {
        self.apply(|f| {
            if let Some(h) = f.node_mut(id).ok_or("no such component")?.events.remove(event)
                && !f.nodes.iter().any(|n| n.events.values().any(|v| *v == h))
            {
                f.handlers.retain(|x| x.id != h);
            }
            Ok(())
        })
    }
}

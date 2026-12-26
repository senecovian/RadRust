use crate::{Result, components};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};

pub const SCHEMA: u32 = 1;
pub const MAX_BYTES: usize = 4 << 20;
pub const MAX_NODES: usize = 2000;
pub const MAX_DEPTH: usize = 32;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Form {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub root: String,
    pub nodes: Vec<Node>,
    #[serde(default)]
    pub handlers: Vec<Handler>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Node {
    pub id: String,
    pub kind: String,
    pub name: String,
    #[serde(default)]
    pub props: BTreeMap<String, Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layout: Option<Layout>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placement: Option<Placement>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub events: BTreeMap<String, String>,
    #[serde(default)]
    pub children: Vec<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Layout {
    pub kind: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Placement {
    pub bounds_dip: [i32; 4],
    pub anchors: Vec<String>,
    pub proportion: i32,
    pub expand: bool,
    pub border: i32,
}

impl Default for Placement {
    fn default() -> Self {
        Self { bounds_dip: [8, 8, 96, 32], anchors: vec!["left".into(), "top".into()], proportion: 0, expand: false, border: 8 }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Handler {
    pub id: String,
    pub symbol: String,
    pub signature: String,
}

pub fn new_id(prefix: &str) -> String {
    use std::hash::{BuildHasher, Hasher};
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u64(N.fetch_add(1, Ordering::Relaxed));
    h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos()));
    format!("{prefix}-{:016x}", h.finish())
}

const KEYWORDS: &str = "as async await break const continue crate dyn else enum extern false fn for gen if impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while abstract become box do final macro override priv try typeof unsized virtual yield union";
const RESERVED_FILES: &str = "con prn aux nul com1 com2 com3 com4 com5 com6 com7 com8 com9 lpt1 lpt2 lpt3 lpt4 lpt5 lpt6 lpt7 lpt8 lpt9 mod";

pub fn is_keyword(s: &str) -> bool {
    KEYWORDS.split(' ').any(|k| k == s)
}

pub fn check_ident(s: &str) -> Result<()> {
    let ok = s.len() <= 64
        && s.starts_with(|c: char| c.is_ascii_alphabetic())
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !is_keyword(s);
    ok.then_some(()).ok_or_else(|| format!("'{s}' is not a usable Rust identifier"))
}

pub fn snake(s: &str) -> String {
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if c.is_ascii_uppercase() && i > 0 && !out.ends_with('_') {
            out.push('_');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

pub fn pascal(s: &str) -> String {
    s.split('_').map(|p| {
        let mut c = p.chars();
        c.next().map_or(String::new(), |f| f.to_ascii_uppercase().to_string() + c.as_str())
    }).collect()
}

pub fn check_form_name(s: &str) -> Result<()> {
    check_ident(s)?;
    let m = snake(s);
    check_ident(&m)?;
    if RESERVED_FILES.split(' ').any(|r| r == m) || !s.starts_with(|c: char| c.is_ascii_uppercase()) {
        return Err(format!("'{s}' is not a usable form name (use PascalCase)"));
    }
    Ok(())
}

impl Form {
    pub fn new(name: &str, title: &str) -> Self {
        let root = new_id("window");
        let mut node = Node { id: root.clone(), kind: "wx.frame".into(), name: snake(name), layout: Some(Layout { kind: "absolute".into() }), ..Default::default() };
        node.props.insert("title".into(), title.into());
        node.props.insert("clientSizeDip".into(), serde_json::json!([624, 441]));
        Self { schema_version: SCHEMA, id: new_id("form"), name: name.into(), root, nodes: vec![node], handlers: vec![], extra: Map::new() }
    }

    pub fn parse(text: &str) -> Result<Self> {
        if text.len() > MAX_BYTES {
            return Err("form file exceeds 4 MiB".into());
        }
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let v: Value = serde_json::from_str(text).map_err(|e| format!("line {} column {}: {e}", e.line(), e.column()))?;
        if v["schemaVersion"].as_u64().is_some_and(|n| n > SCHEMA as u64) {
            return Err(format!("schema {} is newer than supported {SCHEMA}; opening read-only", v["schemaVersion"]));
        }
        let form: Form = serde_json::from_str(text).map_err(|e| format!("line {} column {}: {e}", e.line(), e.column()))?;
        form.validate()?;
        Ok(form)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default() + "\n"
    }

    pub fn node(&self, id: &str) -> Option<&Node> {
        self.nodes.iter().find(|n| n.id == id)
    }

    pub fn node_mut(&mut self, id: &str) -> Option<&mut Node> {
        self.nodes.iter_mut().find(|n| n.id == id)
    }

    pub fn by_name(&self, name: &str) -> Option<&Node> {
        self.nodes.iter().find(|n| n.name == name)
    }

    pub fn parent_of(&self, id: &str) -> Option<&Node> {
        self.nodes.iter().find(|n| n.children.iter().any(|c| c == id))
    }

    pub fn subtree(&self, id: &str) -> Vec<String> {
        let mut out = vec![id.to_string()];
        let mut i = 0;
        while i < out.len() {
            if let Some(n) = self.node(&out[i]) {
                out.extend(n.children.clone());
            }
            i += 1;
        }
        out
    }

    pub fn handler(&self, id: &str) -> Option<&Handler> {
        self.handlers.iter().find(|h| h.id == id)
    }

    pub fn unique_name(&self, stem: &str) -> String {
        (1..).map(|i| format!("{stem}_{i}")).find(|n| self.by_name(n).is_none()).unwrap_or_default()
    }

    pub fn validate(&self) -> Result<()> {
        if self.schema_version != SCHEMA {
            return Err(format!("unsupported schema {}", self.schema_version));
        }
        check_form_name(&self.name)?;
        if self.nodes.len() > MAX_NODES {
            return Err("too many components".into());
        }
        let (mut ids, mut names) = (BTreeSet::new(), BTreeSet::new());
        for n in &self.nodes {
            if !ids.insert(n.id.as_str()) {
                return Err(format!("duplicate id {}", n.id));
            }
            check_ident(&n.name)?;
            if !names.insert(n.name.to_ascii_lowercase()) {
                return Err(format!("duplicate component name {}", n.name));
            }
        }
        let root = self.node(&self.root).ok_or("missing root")?;
        if root.kind != "wx.frame" {
            return Err("root must be wx.frame".into());
        }
        let mut seen = BTreeSet::new();
        let mut stack = vec![(root, 0)];
        while let Some((n, depth)) = stack.pop() {
            if depth > MAX_DEPTH || !seen.insert(n.id.as_str()) {
                return Err(format!("cycle, shared child or excessive depth at {}", n.name));
            }
            let desc = components::find(&n.kind);
            if !n.children.is_empty() && desc.is_some_and(|d| !d.container) {
                return Err(format!("{} cannot have children", n.name));
            }
            for c in &n.children {
                let child = self.node(c).ok_or_else(|| format!("{} references missing child {c}", n.name))?;
                if child.kind == "wx.frame" {
                    return Err("a frame cannot be a child".into());
                }
                stack.push((child, depth + 1));
            }
        }
        if seen.len() != self.nodes.len() {
            return Err("unreachable components".into());
        }
        for n in &self.nodes {
            let Some(d) = components::find(&n.kind) else { continue };
            for (k, v) in &n.props {
                if let Some(p) = d.prop(k) {
                    p.ty.check(v).map_err(|e| format!("{}.{k}: {e}", n.name))?;
                }
            }
            for (ev, hid) in &n.events {
                let sig = d.signature(ev).ok_or_else(|| format!("{} has no event {ev}", n.name))?;
                let h = self.handler(hid).ok_or_else(|| format!("{}.{ev}: missing handler {hid}", n.name))?;
                if h.signature != sig {
                    return Err(format!("{}.{ev}: signature {} expected {sig}", n.name, h.signature));
                }
            }
        }
        self.handlers.iter().try_for_each(|h| check_ident(&h.symbol))
    }
}

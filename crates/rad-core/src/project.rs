use crate::{Result, codegen, components, model::*, source};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Meta {
    pub schema_version: u32,
    pub forms: Vec<String>,
    #[serde(default)]
    pub startup: String,
}

pub struct Project {
    pub root: PathBuf,
    pub meta: Meta,
    seen: BTreeMap<PathBuf, Vec<u8>>,
}

pub const META: &str = ".radrust/project.json";
const JOURNAL: &str = ".radrust/journal.json";

fn io<T>(r: std::io::Result<T>, p: &Path) -> Result<T> {
    r.map_err(|e| format!("{}: {e}", p.display()))
}

pub fn form_path(name: &str) -> String {
    format!("forms/{}.rad.json", snake(name))
}

pub fn user_path(name: &str) -> String {
    format!("src/forms/{}.rs", snake(name))
}

pub fn generated_path(name: &str) -> String {
    format!("src/generated/{}.rs", snake(name))
}

pub fn package_name(dir_name: &str) -> String {
    let s: String = dir_name.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).collect();
    let s = s.trim_matches(['_', '-']);
    if s.starts_with(|c: char| c.is_ascii_alphabetic()) && !is_keyword(s) { s.into() } else { "rad_app".into() }
}

pub fn user_module(form: &str) -> String {
    let ty = pascal(form);
    format!("use crate::generated::prelude::*;\nuse crate::generated::{}::{ty}Ui;\n\n#[derive(Default)]\npub struct {ty}State {{}}\n", snake(form))
}

fn main_rs(startup: &str) -> String {
    format!("#![windows_subsystem = \"windows\"]\n\nmod forms;\nmod generated;\n\nfn main() {{\n    let _ = wxdragon::main(|_| {{\n        wxdragon::app::set_appearance(wxdragon::appearance::Appearance::System);\n        generated::{}::open();\n    }});\n}}\n", snake(startup))
}

const BUILD_RS: &str = "fn main() {\n    println!(\"cargo::rerun-if-changed=app.manifest\");\n    if std::env::var(\"CARGO_CFG_TARGET_ENV\").as_deref() == Ok(\"msvc\") {\n        let dir = std::env::var(\"CARGO_MANIFEST_DIR\").unwrap_or_default();\n        println!(\"cargo::rustc-link-arg-bins=/MANIFEST:EMBED\");\n        println!(\"cargo::rustc-link-arg-bins=/MANIFESTINPUT:{dir}\\\\app.manifest\");\n    }\n}\n";

pub const APP_MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <dependency><dependentAssembly><assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/></dependentAssembly></dependency>
  <application xmlns="urn:schemas-microsoft-com:asm.v3"><windowsSettings>
    <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
    <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
    <activeCodePage xmlns="http://schemas.microsoft.com/SMI/2019/WindowsSettings">UTF-8</activeCodePage>
  </windowsSettings></application>
</assembly>
"#;

fn atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(dir) = path.parent() {
        io(fs::create_dir_all(dir), dir)?;
    }
    let tmp = path.with_extension(format!("{}.radtmp", path.extension().and_then(|e| e.to_str()).unwrap_or("")));
    let mut f = io(fs::File::create(&tmp), &tmp)?;
    io(f.write_all(bytes).and_then(|_| f.sync_all()), &tmp)?;
    drop(f);
    io(fs::rename(&tmp, path), path)
}

impl Project {
    pub fn create(dir: &Path, name: &str) -> Result<Self> {
        if dir.join("Cargo.toml").exists() || dir.join(META).exists() {
            return Err(format!("{} already contains a project", dir.display()));
        }
        let form = Form::new("MainForm", name);
        let cargo = format!("[package]\nname = \"{}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nwxdragon = \"=0.9.25\"\n\n[workspace]\n", package_name(name));
        let files = [
            ("Cargo.toml", cargo),
            ("build.rs", BUILD_RS.into()),
            ("app.manifest", APP_MANIFEST.into()),
            (".gitignore", "/target\n/.radrust/journal.json\n/.radrust/recovery\n".into()),
            ("src/main.rs", main_rs("MainForm")),
            ("src/forms/mod.rs", "pub mod main_form;\n".into()),
            (&user_path("MainForm"), user_module("MainForm")),
        ];
        for (p, text) in &files {
            atomic(&dir.join(p), text.as_bytes())?;
        }
        for d in ["assets", "tests"] {
            io(fs::create_dir_all(dir.join(d)), dir)?;
        }
        let mut project = Self { root: dir.into(), meta: Meta { schema_version: 1, forms: vec!["MainForm".into()], startup: "MainForm".into() }, seen: BTreeMap::new() };
        project.save(&[&form], &[])?;
        Ok(project)
    }

    pub fn open(path: &Path) -> Result<Self> {
        let root = if path.is_file() { path.parent().map(|p| if p.ends_with(".radrust") { p.parent().unwrap_or(p) } else { p }).unwrap_or(path).to_path_buf() } else { path.to_path_buf() };
        recover(&root)?;
        let meta = if root.join(META).exists() {
            let p = root.join(META);
            let meta: Meta = serde_json::from_str(&io(fs::read_to_string(&p), &p)?).map_err(|e| format!("{META}: {e}"))?;
            meta.forms.iter().try_for_each(|f| check_form_name(f))?;
            meta
        } else if root.join("Cargo.toml").exists() {
            Meta { schema_version: 1, forms: vec![], startup: String::new() }
        } else {
            return Err(format!("{} is not a Cargo project", root.display()));
        };
        Ok(Self { root, meta, seen: BTreeMap::new() })
    }

    pub fn read(&mut self, rel: &str) -> Result<String> {
        let p = self.root.join(rel);
        let bytes = io(fs::read(&p), &p)?;
        let text = String::from_utf8(bytes.clone()).map_err(|_| format!("{rel} is not UTF-8"))?;
        self.seen.insert(rel.into(), bytes);
        Ok(text)
    }

    pub fn load_form(&mut self, name: &str) -> Result<Form> {
        let rel = form_path(name);
        let form = Form::parse(&self.read(&rel)?).map_err(|e| format!("{rel}: {e}"))?;
        if form.name != name {
            return Err(format!("{rel}: form is named {}", form.name));
        }
        Ok(form)
    }

    pub fn changed_externally(&self, rel: &str) -> bool {
        self.seen.get(Path::new(rel)).is_some_and(|old| fs::read(self.root.join(rel)).ok().as_ref() != Some(old))
    }

    pub fn generate(&self, forms: &[&Form]) -> Result<Vec<(String, String)>> {
        let mut names = self.meta.forms.clone();
        for f in forms {
            if !names.contains(&f.name) {
                names.push(f.name.clone());
            }
        }
        let mut out = vec![("src/generated/mod.rs".to_string(), codegen::modules(&names)), ("src/generated/runtime.rs".to_string(), codegen::runtime())];
        for f in forms {
            out.push((generated_path(&f.name), codegen::form_module(f)?.text));
        }
        Ok(out)
    }

    pub fn save(&mut self, forms: &[&Form], sources: &[(&str, &str)]) -> Result<Vec<String>> {
        let mut files: Vec<(String, String)> = vec![(META.into(), serde_json::to_string_pretty(&self.meta).unwrap_or_default() + "\n")];
        files.extend(sources.iter().map(|(p, t)| (p.to_string(), t.to_string())));
        files.extend(forms.iter().map(|f| (form_path(&f.name), f.to_json())));
        if !forms.is_empty() {
            match self.generate(forms) {
                Ok(g) => files.extend(g),
                Err(e) if forms.iter().all(|f| f.nodes.iter().all(|n| components::find(&n.kind).is_some())) => return Err(e),
                Err(_) => {}
            }
        }
        files.retain(|(p, t)| fs::read(self.root.join(p)).ok().as_deref() != Some(t.as_bytes()));
        if let Some((p, _)) = files.iter().find(|(p, _)| !p.starts_with("src/generated/") && p != META && self.changed_externally(p)) {
            return Err(format!("{p} changed outside RadRust; reload it before saving"));
        }
        if !files.is_empty() {
            let journal: Vec<(String, Option<String>)> = files.iter().map(|(p, _)| (p.clone(), fs::read_to_string(self.root.join(p)).ok())).collect();
            atomic(&self.root.join(JOURNAL), serde_json::to_string(&journal).unwrap_or_default().as_bytes())?;
            for (p, t) in &files {
                if let Err(e) = atomic(&self.root.join(p), t.as_bytes()) {
                    recover(&self.root)?;
                    return Err(e);
                }
            }
            io(fs::remove_file(self.root.join(JOURNAL)), &self.root)?;
        }
        for (p, t) in &files {
            self.seen.insert(p.into(), t.as_bytes().to_vec());
        }
        Ok(files.into_iter().map(|f| f.0).collect())
    }

    pub fn add_form(&mut self, name: &str) -> Result<Form> {
        check_form_name(name)?;
        if self.meta.forms.iter().any(|f| snake(f) == snake(name)) || self.root.join(form_path(name)).exists() {
            return Err(format!("form {name} already exists"));
        }
        let form = Form::new(name, name);
        let mod_path = "src/forms/mod.rs";
        let mut mods = fs::read_to_string(self.root.join(mod_path)).unwrap_or_default();
        mods += &format!("pub mod {};\n", snake(name));
        let mut sources = vec![(mod_path.to_string(), mods)];
        if !self.root.join(user_path(name)).exists() {
            sources.push((user_path(name), user_module(name)));
        }
        if !self.root.join("src/forms/mod.rs").exists() || self.meta.forms.is_empty() {
            let main = fs::read_to_string(self.root.join("src/main.rs")).unwrap_or_default();
            if !main.contains("mod generated;") {
                return Err("add 'mod forms; mod generated;' to src/main.rs first; RadRust does not rewrite an existing main.rs".into());
            }
        }
        self.meta.forms.push(name.into());
        if self.meta.startup.is_empty() {
            self.meta.startup = name.into();
        }
        let refs: Vec<(&str, &str)> = sources.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        self.save(&[&form], &refs)?;
        Ok(form)
    }

    pub fn set_startup(&mut self, name: &str) -> Result<()> {
        let main = self.read("src/main.rs")?;
        let old = format!("generated::{}::open", snake(&self.meta.startup));
        if !main.contains(&old) {
            return Err("src/main.rs no longer contains the startup call; edit it by hand".into());
        }
        let new = main.replace(&old, &format!("generated::{}::open", snake(name)));
        self.meta.startup = name.into();
        self.save(&[], &[("src/main.rs", &new)]).map(|_| ())
    }

    pub fn drift(&mut self) -> Result<Vec<String>> {
        let forms: Vec<Form> = self.meta.forms.clone().iter().map(|n| self.load_form(n)).collect::<Result<_>>()?;
        for f in &forms {
            for h in &f.handlers {
                let text = self.read(&user_path(&f.name))?;
                if source::find_handler(&text, &h.symbol)?.is_none() {
                    return Err(format!("{}: handler {} is missing", user_path(&f.name), h.symbol));
                }
            }
        }
        let refs: Vec<&Form> = forms.iter().collect();
        Ok(self.generate(&refs)?.into_iter().filter(|(p, t)| fs::read(self.root.join(p)).ok().as_deref() != Some(t.as_bytes())).map(|f| f.0).collect())
    }

    pub fn regenerate(&mut self) -> Result<Vec<String>> {
        let forms: Vec<Form> = self.meta.forms.clone().iter().map(|n| self.load_form(n)).collect::<Result<_>>()?;
        self.save(&forms.iter().collect::<Vec<_>>(), &[])
    }
}

pub fn recover(root: &Path) -> Result<()> {
    let p = root.join(JOURNAL);
    let Ok(text) = fs::read_to_string(&p) else { return Ok(()) };
    let entries: Vec<(String, Option<String>)> = serde_json::from_str(&text).map_err(|e| format!("corrupt recovery journal: {e}"))?;
    for (rel, old) in entries {
        if Path::new(&rel).components().any(|c| !matches!(c, std::path::Component::Normal(_))) {
            return Err(format!("recovery journal path escapes project: {rel}"));
        }
        match old {
            Some(t) => atomic(&root.join(&rel), t.as_bytes())?,
            None => {
                let _ = fs::remove_file(root.join(&rel));
            }
        }
    }
    io(fs::remove_file(&p), &p)
}

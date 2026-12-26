use crate::App;
use rad_core::{codegen, document::Document, project::*, tools::{self, Job, Output}};
use std::path::Path;
use std::sync::OnceLock;
use wxdragon::widgets::styledtextctrl::StyledTextCtrl;

static ENV: OnceLock<Vec<(String, String)>> = OnceLock::new();

fn env() -> &'static [(String, String)] {
    ENV.get_or_init(|| {
        let mut e = tools::build_env();
        if std::env::var_os("CARGO_TARGET_DIR").is_none()
            && let Some(d) = tools::target_dir()
        {
            e.push(("CARGO_TARGET_DIR".into(), d.display().to_string()));
        }
        e
    })
}

pub fn prepare_env() {
    std::thread::spawn(env);
}

#[derive(Clone)]
pub enum Kind {
    Build { then_run: bool },
    Run,
    Tool(Vec<&'static str>),
}

pub struct Running {
    job: Job,
    kind: Kind,
    executable: Option<std::path::PathBuf>,
    revision: Vec<String>,
}

impl App {
    fn snapshot(&self) -> Vec<String> {
        let st = self.st.borrow();
        st.docs.values().map(|d| d.form.to_json()).chain(st.tabs.iter().map(|t| t.stc.get_text())).collect()
    }

    pub fn dirty(&self) -> bool {
        let st = self.st.borrow();
        st.docs.values().any(Document::dirty) || st.tabs.iter().any(|t| t.stc.is_modified() && !t.key.starts_with("src/generated/"))
    }

    pub fn update_title(&self) {
        let dirty = self.dirty();
        let name = self.st.borrow().project.as_ref().and_then(|p| p.root.file_name().map(|n| n.to_string_lossy().into_owned()));
        let title = name.map_or("RadRust".into(), |n| format!("{n}{} — RadRust", if dirty { " •" } else { "" }));
        if self.v.frame.get_title() != title {
            self.v.frame.set_title(&title);
        }
    }

    pub fn save_all(&self) -> bool {
        let tabs = self.st.borrow().tabs.clone();
        let sources: Vec<(String, String, StyledTextCtrl)> = tabs.iter().filter(|t| t.stc.is_modified() && !t.key.starts_with("src/generated/")).map(|t| (t.key.clone(), t.text(), t.stc)).collect();
        let result = {
            let mut st = self.st.borrow_mut();
            let st = &mut *st;
            let Some(project) = st.project.as_mut() else { return false };
            let forms: Vec<_> = st.docs.values().filter(|d| d.dirty() || !project.changed_externally(&form_path(&d.form.name))).map(|d| &d.form).collect();
            let refs: Vec<(&str, &str)> = sources.iter().map(|s| (s.0.as_str(), s.1.as_str())).collect();
            project.save(&forms, &refs)
        };
        match result {
            Ok(written) => {
                sources.iter().for_each(|s| s.2.set_save_point());
                self.st.borrow_mut().docs.values_mut().for_each(Document::mark_saved);
                self.clear_recovery();
                self.reload_clean();
                if !written.is_empty() {
                    self.fill_files();
                }
                self.status(&format!("Saved {} file(s)", written.len()));
                self.update_title();
                true
            }
            Err(e) => {
                self.alert(&format!("Save failed: {e}"));
                false
            }
        }
    }

    pub fn reload_clean(&self) {
        let mut st = self.st.borrow_mut();
        let st = &mut *st;
        let Some(project) = st.project.as_mut() else { return };
        for t in st.tabs.iter_mut().filter(|t| !t.stc.is_modified()) {
            if project.changed_externally(&t.key)
                && let Ok(text) = project.read(&t.key)
            {
                t.load(&text);
            }
        }
    }

    pub fn check_external(&self) {
        self.reload_clean();
        let mut messages = vec![];
        {
            let mut st = self.st.borrow_mut();
            let st = &mut *st;
            let Some(project) = st.project.as_mut() else { return };
            for (name, doc) in &mut st.docs {
                let rel = form_path(name);
                if project.changed_externally(&rel) {
                    if doc.dirty() {
                        messages.push(format!("{rel} changed on disk and has unsaved edits here; reopen the project to take the disk version"));
                    } else {
                        match project.load_form(name) {
                            Ok(f) => {
                                *doc = Document::new(f);
                                st.stale = true;
                            }
                            Err(e) => messages.push(e),
                        }
                    }
                }
            }
        }
        for m in messages {
            self.status(&m);
        }
    }

    fn recovery(&self) -> Option<std::path::PathBuf> {
        self.st.borrow().project.as_ref().map(|p| p.root.join(".radrust/recovery"))
    }

    pub fn autosave(&self) {
        let Some(dir) = self.recovery() else { return };
        if !self.dirty() {
            return;
        }
        let st = self.st.borrow();
        let files = st.docs.values().filter(|d| d.dirty()).map(|d| (form_path(&d.form.name), d.form.to_json())).chain(st.tabs.iter().filter(|t| t.stc.is_modified()).map(|t| (t.key.clone(), t.text())));
        let all: Vec<(String, String)> = files.collect();
        let _ = std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(dir.join("snapshot.json"), serde_json::to_string(&all).unwrap_or_default()));
    }

    pub fn clear_recovery(&self) {
        if let Some(d) = self.recovery() {
            let _ = std::fs::remove_file(d.join("snapshot.json"));
        }
    }

    pub fn offer_recovery(&self) {
        let Some(path) = self.recovery().map(|d| d.join("snapshot.json")).filter(|p| p.is_file()) else { return };
        if self.confirm("Unsaved work from a previous session was found. Restore it into the editor?") {
            let entries: Vec<(String, String)> = std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
            for (rel, text) in entries {
                let form = self.st.borrow().docs.keys().find(|n| form_path(n) == rel).cloned();
                if let Some(n) = form {
                    if let Ok(f) = rad_core::model::Form::parse(&text) {
                        self.st.borrow_mut().docs.get_mut(&n).map(|d| d.apply(|cur| Ok(*cur = f)));
                    }
                } else {
                    self.open_file(&rel);
                    if let Some(t) = self.tab_index(&rel).and_then(|i| self.st.borrow().tabs.get(i).cloned()) {
                        t.stc.set_text(text.trim_start_matches('\u{feff}'));
                    } else if let Some(t) = self.st.borrow().tabs.iter().find(|t| t.key == rel) {
                        t.stc.set_text(&text);
                    }
                }
            }
        }
        let _ = std::fs::remove_file(path);
    }

    pub fn cargo(&self, kind: Kind) {
        if self.st.borrow().job.is_some() {
            return self.status("Another operation is running; stop it first (Ctrl+F2)");
        }
        let Some(root) = self.st.borrow().project.as_ref().map(|p| p.root.clone()) else { return };
        if !self.trusted() {
            if !self.confirm("Building runs code from this project (build scripts, macros and the application). Do you trust it?") {
                return;
            }
            self.set_trust(true);
        }
        let blocked = {
            let st = self.st.borrow();
            st.project.as_ref().and_then(|p| p.meta.forms.iter().find(|f| st.docs.get(*f).is_none_or(|d| d.form.nodes.iter().any(|n| rad_core::components::find(&n.kind).is_none()))).cloned())
        };
        if let Some(f) = blocked {
            return self.alert(&format!("Cannot build: form {f} is damaged or uses unknown components. Repair it and reopen the project."));
        }
        if !self.save_all() {
            return;
        }
        let args = match &kind {
            Kind::Tool(a) => a.clone(),
            _ if self.st.borrow().release => vec!["build", "--release", "--message-format=json"],
            _ => vec!["build", "--message-format=json"],
        };
        self.v.problems.clear();
        self.st.borrow_mut().diagnostics.clear();
        self.st.borrow_mut().log.clear();
        self.v.log.clear();
        self.show_output(true);
        self.log(&format!("> cargo {}", args.join(" ")));
        match Job::cargo(&args, &root, env()) {
            Ok(job) => {
                let revision = self.snapshot();
                self.st.borrow_mut().job = Some(Running { job, kind, executable: None, revision });
                self.status("Working…");
            }
            Err(e) => self.alert(&format!("cannot start cargo: {e}")),
        }
    }

    fn launch(&self, exe: &Path) {
        let Some(root) = self.st.borrow().project.as_ref().map(|p| p.root.clone()) else { return };
        let params = self.st.borrow().params.clone();
        match Job::start(exe, &params.split_whitespace().collect::<Vec<_>>(), &root, &[]) {
            Ok(job) => {
                let revision = self.snapshot();
                self.st.borrow_mut().job = Some(Running { job, kind: Kind::Run, executable: None, revision });
                self.status(&format!("Running {}", exe.display()));
                self.log(&format!("> {}", exe.display()));
            }
            Err(e) => self.alert(&format!("cannot start {}: {e}", exe.display())),
        }
    }

    pub fn stop(&self) {
        let job = self.st.borrow_mut().job.take();
        if let Some(mut r) = job {
            r.job.kill();
            self.status("Stopped");
        }
    }

    pub fn poll_job(&self) {
        let outputs = match self.st.borrow_mut().job.as_mut() {
            Some(r) => r.job.poll(100),
            None => return,
        };
        for o in outputs {
            match o {
                Output::Line(l) => {
                    if self.st.borrow().log.len() < 4000 {
                        self.log(&l);
                    }
                }
                Output::Diagnostic(d) => {
                    let text = format!("{}: {}  {}:{}", d.level, d.message, d.file, d.line);
                    if !self.st.borrow().diagnostics.iter().any(|x| x.message == d.message && x.file == d.file && x.line == d.line) {
                        self.v.problems.append(&text);
                        self.log(&d.rendered);
                        self.st.borrow_mut().diagnostics.push(d);
                    }
                }
                Output::Executable(e) => {
                    if let Some(r) = self.st.borrow_mut().job.as_mut() {
                        r.executable = Some(e);
                    }
                }
                Output::Done(ok) => {
                    let Some(r) = self.st.borrow_mut().job.take() else { return };
                    let stale = r.revision != self.snapshot();
                    self.log(if ok { "Finished" } else { "Failed" });
                    self.status(&format!("{}{}", if ok { "Finished successfully" } else { "Failed — see Problems and Output" }, if stale { " (code changed since start)" } else { "" }));
                    if !ok && !self.st.borrow().diagnostics.is_empty() {
                        self.v.output.set_selection(0);
                    }
                    self.reload_clean();
                    match (r.kind, r.executable) {
                        (Kind::Build { then_run: true }, Some(exe)) if ok => self.launch(&exe),
                        _ => {}
                    }
                }
            }
        }
    }

    pub fn open_diagnostic(&self, index: usize) {
        let Some(d) = self.st.borrow().diagnostics.get(index).cloned() else { return };
        if d.file.is_empty() {
            return self.alert(&d.rendered);
        }
        let generated = self.st.borrow().docs.iter().find(|(n, _)| generated_path(n) == d.file).map(|(n, doc)| (n.clone(), doc.form.clone()));
        if let Some((name, form)) = generated
            && let Ok(g) = codegen::form_module(&form)
            && let Some((_, node)) = g.map.iter().rev().find(|m| m.0 <= d.line)
        {
            self.open_file(&form_path(&name));
            return self.select(vec![node.clone()]);
        }
        self.open_file(&d.file);
        self.goto(d.line.max(1), d.column.max(1));
    }
}

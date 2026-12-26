use crate::{App, canvas};
use rad_core::{components, model::Form, project::*, source};
use std::path::Path;
use std::rc::Rc;
use wxdragon::prelude::*;
use wxdragon::widgets::styledtextctrl::StyledTextCtrl;

#[derive(Clone)]
pub struct Tab {
    pub key: String,
    pub form: Option<String>,
    pub page: Panel,
    pub canvas: Option<Panel>,
    pub stc: StyledTextCtrl,
    pub design: bool,
    pub crlf: bool,
    pub bom: bool,
}

impl Tab {
    pub fn text(&self) -> String {
        let t = self.stc.get_text();
        let t = if self.crlf { t.replace("\r\n", "\n").replace('\n', "\r\n") } else { t };
        if self.bom { format!("\u{feff}{t}") } else { t }
    }

    pub fn load(&mut self, text: &str) {
        self.bom = text.starts_with('\u{feff}');
        self.crlf = text.contains("\r\n");
        let at = self.stc.get_current_pos();
        self.stc.set_text(text.trim_start_matches('\u{feff}'));
        self.stc.empty_undo_buffer();
        self.stc.set_save_point();
        self.stc.goto_pos(at);
    }
}

impl App {
    fn add_tab(&self, key: &str, title: &str, form: Option<String>, text: &str) -> usize {
        let page = Panel::builder(&self.v.tabs).build();
        let sizer = BoxSizer::builder(Orientation::Vertical).build();
        let canvas = form.as_ref().map(|_| Panel::builder(&page).build());
        let stc = StyledTextCtrl::builder(&page).build();
        crate::code::setup(&stc, key.ends_with(".rs"), self.dark);
        if let Some(c) = &canvas {
            sizer.add(c, 1, SizerFlag::Expand, 0);
            stc.show(false);
        }
        sizer.add(&stc, 1, SizerFlag::Expand, 0);
        let mut modes = vec![];
        if form.is_some() {
            let row = BoxSizer::builder(Orientation::Horizontal).build();
            row.add_stretch_spacer(1);
            for label in ["Code", "Design"] {
                let b = Button::builder(&page).with_label(label).build();
                row.add(&b, 0, SizerFlag::All, 2);
                modes.push((b, label == "Design"));
            }
            sizer.add_sizer(&row, 0, SizerFlag::Expand, 0);
        }
        page.set_sizer(sizer, true);
        let mut tab = Tab { key: key.into(), form, page, canvas, stc, design: canvas.is_some(), crlf: false, bom: false };
        tab.load(text);
        if key.ends_with(".rs") {
            crate::code::highlight(&tab.stc);
        }
        let index = {
            let mut st = self.st.borrow_mut();
            st.tabs.push(tab);
            st.tabs.len() - 1
        };
        self.syncing.set(true);
        self.v.tabs.add_page(&page, title, false, None);
        self.syncing.set(false);
        if let Some(app) = self.rc() {
            if let Some(c) = canvas {
                canvas::attach(&app, c);
            }
            for (b, design) in modes {
                let a = app.clone();
                b.on_click(move |_| a.set_mode(design));
            }
        }
        index
    }

    pub fn activate(&self, index: usize) {
        let changed = {
            let mut st = self.st.borrow_mut();
            let changed = st.current != index;
            st.current = index;
            st.drag = None;
            st.stale = true;
            changed
        };
        if changed {
            let root = self.with_doc(|d| d.form.root.clone());
            self.st.borrow_mut().selection = root.into_iter().collect();
        }
    }

    fn show_tab(&self, index: usize) {
        self.syncing.set(true);
        self.v.tabs.change_selection(index);
        self.syncing.set(false);
        self.activate(index);
    }

    pub fn set_mode(&self, design: bool) {
        let tab = {
            let mut st = self.st.borrow_mut();
            let i = st.current;
            let Some(t) = st.tabs.get_mut(i).filter(|t| t.canvas.is_some()) else { return };
            t.design = design;
            t.clone()
        };
        if let Some(c) = tab.canvas {
            c.show(design);
            tab.stc.show(!design);
            tab.page.layout();
            if design { c.set_focus() } else { tab.stc.set_focus() }
        }
        self.st.borrow_mut().stale = true;
    }

    pub fn toggle_mode(&self) {
        let design = {
            let st = self.st.borrow();
            st.tabs.get(st.current).map(|t| t.design)
        };
        if let Some(d) = design {
            self.set_mode(!d);
        }
    }

    pub fn tab_index(&self, key: &str) -> Option<usize> {
        self.st.borrow().tabs.iter().position(|t| t.key == key)
    }

    pub fn open_file(&self, rel: &str) {
        let form = self.st.borrow().docs.keys().find(|n| user_path(n) == rel || form_path(n) == rel).cloned();
        if let Some(name) = form
            && let Some(i) = self.tab_index(&user_path(&name))
        {
            self.show_tab(i);
            self.set_mode(rel == form_path(&name));
            return;
        }
        let index = match self.tab_index(rel) {
            Some(i) => i,
            None => {
                let text = self.st.borrow_mut().project.as_mut().map(|p| p.read(rel));
                match text {
                    Some(Ok(t)) => self.add_tab(rel, rel, None, &t),
                    Some(Err(e)) => return self.status(&e),
                    None => return,
                }
            }
        };
        self.show_tab(index);
        self.v.tabs.layout();
    }

    pub fn open_project(&self, path: &Path) {
        let mut project = match Project::open(path) {
            Ok(p) => p,
            Err(e) => return self.alert(&e),
        };
        if self.dirty() && !self.confirm("Discard unsaved changes in the open project?") {
            return;
        }
        self.stop();
        self.syncing.set(true);
        let old = std::mem::take(&mut self.st.borrow_mut().tabs);
        for (i, t) in old.iter().enumerate().rev() {
            self.v.tabs.remove_page(i);
            t.page.destroy();
        }
        self.syncing.set(false);
        let mut docs = std::collections::BTreeMap::new();
        let mut sources = vec![];
        let mut broken = vec![];
        for name in project.meta.forms.clone() {
            match project.load_form(&name) {
                Ok(f) => {
                    sources.push((name.clone(), project.read(&user_path(&name)).unwrap_or_default()));
                    docs.insert(name, rad_core::document::Document::new(f));
                }
                Err(e) => broken.push((name, e)),
            }
        }
        let startup = project.meta.startup.clone();
        let title = project.root.display().to_string();
        {
            let mut st = self.st.borrow_mut();
            st.project = Some(project);
            st.docs = docs;
            st.current = usize::MAX;
            st.selection.clear();
            st.diagnostics.clear();
        }
        self.v.problems.clear();
        for (name, text) in &sources {
            self.add_tab(&user_path(name), name, Some(name.clone()), text);
        }
        self.fill_files();
        let first = self.tab_index(&user_path(&startup)).or_else(|| (!sources.is_empty()).then_some(0));
        if let Some(i) = first {
            self.show_tab(i);
        } else if broken.is_empty() {
            self.open_file("Cargo.toml");
        }
        for (name, e) in broken {
            self.v.problems.append(&format!("error: {e}"));
            self.log(&format!("{e}\nThe file was left unchanged. Repair it, save, and reopen the project."));
            self.open_file(&form_path(&name));
            self.show_output(true);
        }
        self.offer_recovery();
        self.status(&format!("Opened {title}"));
        self.st.borrow_mut().stale = true;
    }

    pub fn fill_files(&self) {
        let Some(root) = self.st.borrow().project.as_ref().map(|p| p.root.clone()) else { return };
        let tree = self.v.files;
        self.syncing.set(true);
        tree.delete_all_items();
        let name = root.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if let Some(top) = tree.add_root_with_data(&name, String::new(), None, None) {
            let mut stack = vec![(root.clone(), top.clone(), 0)];
            while let Some((dir, parent, depth)) = stack.pop() {
                let mut entries: Vec<_> = std::fs::read_dir(&dir).into_iter().flatten().flatten().collect();
                entries.sort_by_key(|e| (!e.path().is_dir(), e.file_name()));
                for e in entries {
                    let file = e.file_name().to_string_lossy().into_owned();
                    let is_dir = e.file_type().is_ok_and(|t| t.is_dir());
                    if file.starts_with('.') && file != ".gitignore" || file == "target" {
                        continue;
                    }
                    let rel = if is_dir { String::new() } else { e.path().strip_prefix(&root).map(|p| p.to_string_lossy().replace('\\', "/")).unwrap_or_default() };
                    if let Some(item) = tree.append_item_with_data(&parent, &file, rel, None, None)
                        && is_dir
                        && depth < 6
                    {
                        stack.push((e.path(), item, depth + 1));
                    }
                }
            }
            tree.expand_all();
        }
        self.syncing.set(false);
    }

    pub fn default_event(&self, id: &str) {
        let event = self.with_doc(|d| d.form.node(id).and_then(|n| components::find(&n.kind)).and_then(|c| c.events.first()).map(|e| e.name)).flatten();
        match event {
            Some(e) => self.handle_event(id, e),
            None => self.status("This component has no default event"),
        }
    }

    fn source_tab(&self) -> Option<(String, Tab)> {
        let form = self.st.borrow().active_form()?;
        let tab = self.st.borrow().tabs.get(self.tab_index(&user_path(&form))?)?.clone();
        Some((form, tab))
    }

    pub fn handle_event(&self, id: &str, event: &str) {
        let Some((form, tab)) = self.source_tab() else { return };
        let code = tab.stc.get_text();
        let bound = self.with_doc(|d| d.form.node(id).and_then(|n| n.events.get(event)).and_then(|h| d.form.handler(h)).cloned()).flatten();
        let at = match bound {
            Some(h) => match source::find_handler(&code, &h.symbol) {
                Ok(Some(at)) => at,
                Ok(None) => {
                    if !self.confirm(&format!("Handler {} is missing.\n\nYes recreates it. No unbinds the event.", h.symbol)) {
                        self.edit(|d| d.unbind_event(id, event));
                        return;
                    }
                    match source::insert_handler(&code, &form, &h) {
                        Ok((_, at, added)) => {
                            tab.stc.append_text(&added);
                            at
                        }
                        Err(e) => return self.alert(&e),
                    }
                }
                Err(e) => return self.alert(&format!("{}: {e}\nFix the syntax error first.", tab.key)),
            },
            None => {
                if let Err(e) = source::find_handler(&code, "") {
                    return self.alert(&format!("{}: {e}\nFix the syntax error before adding a handler.", tab.key));
                }
                if self.edit(|d| d.bind_event(id, event)).is_none() {
                    return;
                }
                let h = self.with_doc(|d| d.form.node(id).and_then(|n| n.events.get(event)).and_then(|h| d.form.handler(h)).cloned()).flatten();
                let Some(h) = h else { return };
                match source::insert_handler(&code, &form, &h) {
                    Ok((_, at, added)) => {
                        tab.stc.append_text(&added);
                        at
                    }
                    Err(e) => return self.alert(&e),
                }
            }
        };
        self.set_mode(false);
        tab.stc.goto_pos(at as i32);
        tab.stc.ensure_caret_visible();
        tab.stc.set_focus();
    }

    pub fn sync_code(&self, before: &Form, after: &Form) {
        let Some((form, tab)) = self.source_tab() else { return };
        let original = tab.stc.get_text();
        let mut code = original.clone();
        let crlf = code.contains("\r\n");
        for h in before.handlers.iter().filter(|h| after.handler(&h.id).is_none()) {
            code = code.replacen(&source::stub(&form, h, crlf), "", 1);
        }
        for h in after.handlers.iter().filter(|h| before.handler(&h.id).is_none()) {
            if let Ok((next, ..)) = source::insert_handler(&code, &form, h) {
                code = next;
            }
        }
        for n in &before.nodes {
            if let Some(m) = after.node(&n.id).filter(|m| m.name != n.name)
                && let Ok((next, _)) = source::rename_field(&code, &n.name, &m.name)
            {
                code = next;
            }
        }
        if code != original {
            tab.stc.set_text(&code);
        }
    }

    pub fn rename(&self, id: &str, name: &str) {
        let name = name.trim();
        let Some((_, tab)) = self.source_tab() else { return };
        let Some(old) = self.with_doc(|d| d.form.node(id).map(|n| n.name.clone())).flatten() else { return };
        if old == name {
            return;
        }
        let code = tab.stc.get_text();
        let renamed = source::rename_field(&code, &old, name);
        match &renamed {
            Ok((_, n)) if *n > 0 && !self.confirm(&format!("Rename {old} to {name} and update {n} reference(s) in {}?", tab.key)) => return,
            Err(e) if code.contains(&old) => return self.alert(e),
            _ => {}
        }
        if self.edit(|d| d.rename(id, name)).is_some()
            && let Ok((next, n)) = renamed
            && n > 0
        {
            tab.stc.set_text(&next);
        }
    }

    pub fn goto(&self, line: usize, column: usize) {
        self.set_mode(false);
        let stc = {
            let st = self.st.borrow();
            st.tabs.get(st.current).map(|t| t.stc)
        };
        if let Some(stc) = stc {
            let at = source::line_col_to_byte(&stc.get_text(), line, column.saturating_sub(1));
            stc.goto_pos(at as i32);
            stc.ensure_caret_visible();
            stc.set_focus();
        }
    }

    pub fn find(&self, ask: bool) {
        if ask || self.st.borrow().find.is_empty() {
            let prior = self.st.borrow().find.clone();
            let Some(q) = self.ask("Find text", &prior) else { return };
            self.st.borrow_mut().find = q;
        }
        self.set_mode(false);
        let (stc, q) = {
            let st = self.st.borrow();
            (st.tabs.get(st.current).map(|t| t.stc), st.find.clone())
        };
        if let Some(stc) = stc {
            let text = stc.get_text();
            let from = (stc.get_selection_end().max(0) as usize).min(text.len());
            match text.get(from..).and_then(|t| t.find(&q)).map(|i| i + from).or_else(|| text.find(&q)) {
                Some(i) => {
                    stc.set_selection(i as i32, (i + q.len()) as i32);
                    stc.ensure_caret_visible();
                }
                None => self.status("Not found"),
            }
        }
    }

    pub fn close_page(&self) {
        let (index, form, modified) = {
            let st = self.st.borrow();
            let Some(t) = st.tabs.get(st.current) else { return };
            (st.current, t.form.is_some(), t.stc.is_modified())
        };
        if form {
            return self.status("Form pages stay open while the project is open");
        }
        if modified && !self.confirm("Discard unsaved changes in this page?") {
            return;
        }
        self.syncing.set(true);
        let tab = self.st.borrow_mut().tabs.remove(index);
        self.v.tabs.remove_page(index);
        tab.page.destroy();
        self.syncing.set(false);
        self.st.borrow_mut().current = usize::MAX;
        if !self.st.borrow().tabs.is_empty() {
            self.show_tab(index.saturating_sub(1));
        }
    }

    pub fn rc(&self) -> Option<Rc<App>> {
        crate::APP.with(|a| a.borrow().clone())
    }
}

use crate::App;
use rad_core::components;
use wxdragon::prelude::*;
use wxdragon::widgets::styledtextctrl::{MarginType, StyledTextCtrl};

const KEYWORDS: &str = "as async await break const continue crate dyn else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while";
const BOOKMARK: i32 = 1;

fn spans(t: &str) -> Vec<(usize, i32)> {
    let b = t.as_bytes();
    let mut out: Vec<(usize, i32)> = Vec::new();
    let mut i = 0;
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c >= 0x80;
    let mut push = |len: usize, style: i32| match out.last_mut() {
        Some(last) if last.1 == style => last.0 += len,
        _ => out.push((len, style)),
    };
    while i < b.len() {
        let from = i;
        let rest = &b[i..];
        let style = if rest.starts_with(b"//") {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
            1
        } else if rest.starts_with(b"/*") {
            i += 2;
            while i < b.len() && !b[i..].starts_with(b"*/") {
                i += 1;
            }
            i = (i + 2).min(b.len());
            1
        } else if b[i] == b'"' {
            i += 1;
            while i < b.len() && b[i] != b'"' {
                i += if b[i] == b'\\' { 2 } else { 1 };
            }
            i = (i + 1).min(b.len());
            2
        } else if b[i] == b'\'' && rest.len() > 2 && (rest[1] == b'\\' || rest[2] == b'\'') {
            i += 2;
            while i < b.len() && b[i] != b'\'' {
                i += 1;
            }
            i = (i + 1).min(b.len());
            2
        } else if rest.starts_with(b"#[") {
            while i < b.len() && b[i] != b']' && b[i] != b'\n' {
                i += 1;
            }
            i = (i + 1).min(b.len());
            6
        } else if b[i].is_ascii_digit() {
            while i < b.len() && (word(b[i]) || b[i] == b'.' && b.get(i + 1).is_some_and(u8::is_ascii_digit)) {
                i += 1;
            }
            3
        } else if word(b[i]) {
            while i < b.len() && word(b[i]) {
                i += 1;
            }
            let w = &t[from..i];
            if KEYWORDS.split(' ').any(|k| k == w) {
                4
            } else if b.get(i) == Some(&b'!') && b.get(i + 1) != Some(&b'=') {
                i += 1;
                7
            } else if w.starts_with(|c: char| c.is_uppercase()) || matches!(w, "str" | "u8" | "u16" | "u32" | "u64" | "usize" | "i32" | "i64" | "f32" | "f64" | "bool" | "char") {
                5
            } else if b.get(i) == Some(&b'(') {
                8
            } else {
                0
            }
        } else {
            i += 1;
            0
        };
        push(i - from, style);
    }
    out
}

pub fn highlight(stc: &StyledTextCtrl) {
    let text = stc.get_text();
    if text.len() > 400_000 {
        return;
    }
    stc.start_styling(0);
    for (len, style) in spans(&text) {
        stc.set_styling(len as i32, style);
    }
}

pub fn setup(stc: &StyledTextCtrl, rust: bool, dark: bool) {
    let font = Font::builder().with_point_size(11).with_face_name("Cascadia Mono").build();
    let rgb = |c: u32| Colour::rgb((c >> 16) as u8, (c >> 8) as u8, c as u8);
    let pick = |d: u32, l: u32| rgb(if dark { d } else { l });
    let (bg, fg) = (pick(0x1e1f22, 0xffffff), pick(0xd4d7dd, 0x1f2328));
    stc.set_lexer(0);
    for s in 0..40 {
        stc.style_set_background(s, bg);
        stc.style_set_foreground(s, fg);
        if let Some(f) = &font {
            stc.style_set_font(s, f);
        }
    }
    for (s, d, l) in [(1, 0x6a9a62, 0x3b7a2a), (2, 0xd69d6c, 0xa33a12), (3, 0xb5cea8, 0x0f6e52), (4, 0x6cb0ff, 0x0550ae), (5, 0x57c7b8, 0x1d6e7e), (6, 0x9aa0a8, 0x6e6e6e), (7, 0xc792ea, 0x8250df), (8, 0xdcdcaa, 0x6f4e00), (33, 0x6b7078, 0x8c959f)] {
        stc.style_set_foreground(s, pick(d, l));
    }
    stc.style_set_background(33, pick(0x232428, 0xf3f4f6));
    stc.style_set_background(34, pick(0x3d5a80, 0xb6d4fe));
    stc.set_caret_line_visible(true);
    stc.set_caret_line_background(pick(0x282a2f, 0xf0f4fa));
    stc.marker_define(BOOKMARK, 0, pick(0x4aa3ff, 0x0969da), pick(0x4aa3ff, 0x0969da));
    stc.set_margin_type(0, MarginType::Number);
    stc.set_margin_width(0, stc.from_dip_int(46));
    stc.set_margin_width(1, stc.from_dip_int(14));
    stc.set_tab_width(4);
    stc.set_indent(4);
    stc.set_use_tabs(false);
    stc.auto_comp_set_separator(' ' as i32);
    if !rust {
        return;
    }
    let s = *stc;
    stc.on_stc_change(move |_| highlight(&s));
    let s = *stc;
    stc.on_stc_update_ui(move |e| {
        let at = s.get_current_pos();
        let brace = [at - 1, at].into_iter().find(|p| *p >= 0 && "(){}[]".contains(char::from(s.get_char_at(*p) as u8)));
        match brace.map(|p| (p, s.brace_match(p))) {
            Some((p, q)) if q >= 0 => s.brace_highlight(p, q),
            _ => s.brace_highlight(-1, -1),
        }
        let _ = e;
    });
    let s = *stc;
    stc.on_stc_char_added(move |e| {
        if e.get_key() == Some('\n' as i32) {
            let line = s.get_current_line();
            if line > 0 {
                let (from, to) = (s.position_from_line(line - 1), s.position_from_line(line));
                let opens = (from..to).rev().map(|p| s.get_char_at(p) as u8).find(|c| !c.is_ascii_whitespace()) == Some(b'{');
                let indent = s.get_line_indentation(line - 1) + if opens { 4 } else { 0 };
                s.set_line_indentation(line, indent);
                s.goto_pos(s.position_from_line(line) + indent);
            }
        } else if e.get_key() == Some('.' as i32)
            && let Some(app) = crate::APP.with(|a| a.borrow().clone())
        {
            app.complete(false);
        }
    });
}

fn methods(kind: &str) -> &'static str {
    match kind {
        "wx.button" => "set_label get_label enable show set_focus",
        "wx.statictext" => "set_label get_label show",
        "wx.textctrl" => "value change_value set_value append_text clear get_value set_focus enable",
        "wx.checkbox" | "wx.radiobutton" | "wx.togglebutton" => "get_value set_value set_label enable",
        "wx.listbox" | "wx.combobox" | "wx.choice" => "append clear get_count get_selection get_string_selection set_selection",
        "wx.slider" | "wx.spinctrl" | "wx.gauge" => "value set_value set_range",
        "wx.timer" => "start stop on_tick",
        "wx.opendialog" | "wx.savedialog" | "wx.dirdialog" => "show",
        "wx.messagedialog" => "show show_text confirm",
        "wx.statusbar" => "set_status_text",
        "wx.grid" => "set_cell_value get_cell_value set_col_label_value append_rows",
        "wx.treectrl" => "add_root append_item get_selection expand_all",
        "wx.listctrl" => "insert_item set_item_text_by_column insert_column get_item_count",
        _ => "show enable set_focus set_tooltip",
    }
}

impl App {
    pub fn editor(&self) -> Option<StyledTextCtrl> {
        let st = self.st.borrow();
        st.tabs.get(st.current).filter(|t| !t.design).map(|t| t.stc)
    }

    pub fn complete(&self, explicit: bool) {
        let Some(stc) = self.editor() else { return };
        let (line, at) = (stc.get_current_line(), stc.get_current_pos());
        let text = stc.get_text();
        let Some(head) = text.get(..at.max(0) as usize) else { return };
        let _ = line;
        let ident = |c: char| c.is_alphanumeric() || c == '_';
        let prefix = &head[head.trim_end_matches(ident).len()..];
        let before = &head[..head.len() - prefix.len()];
        let mut words: Vec<String> = if before.ends_with("ui.") {
            self.with_doc(|d| d.form.nodes.iter().map(|n| n.name.clone()).collect()).unwrap_or_default()
        } else if let Some(owner) = before.strip_suffix('.').map(|b| &b[b.trim_end_matches(ident).len()..]).filter(|_| before.contains("ui.")) {
            self.with_doc(|d| d.form.nodes.iter().find(|n| n.name == owner && components::find(&n.kind).is_some()).map(|n| methods(&n.kind).split(' ').map(str::to_string).collect())).flatten().unwrap_or_default()
        } else if explicit {
            text.split(|c| !ident(c)).filter(|w| w.len() > 2 && *w != prefix).chain(KEYWORDS.split(' ')).map(str::to_string).collect()
        } else {
            vec![]
        };
        words.retain(|w| w.starts_with(prefix));
        words.sort();
        words.dedup();
        if !words.is_empty() {
            stc.auto_comp_show(prefix.len() as i32, &words.join(" "));
        }
    }

    pub fn toggle_comment(&self) {
        let Some(stc) = self.editor() else { return };
        let (a, b) = (stc.line_from_position(stc.get_selection_start()), stc.line_from_position(stc.get_selection_end()));
        let text = stc.get_text();
        let lines: Vec<&str> = text.split('\n').collect();
        let picked = || (a..=b).filter_map(|i| lines.get(i as usize));
        let uncomment = picked().all(|l| l.trim().is_empty() || l.trim_start().starts_with("//"));
        let next: Vec<String> = lines.iter().enumerate().map(|(i, l)| {
            let inside = (a..=b).contains(&(i as i32)) && !l.trim().is_empty();
            let cut = l.len() - l.trim_start().len();
            match (inside, uncomment) {
                (false, _) => l.to_string(),
                (true, true) => format!("{}{}", &l[..cut], l[cut + 2..].strip_prefix(' ').unwrap_or(&l[cut + 2..])),
                (true, false) => format!("{}// {}", &l[..cut], &l[cut..]),
            }
        }).collect();
        let pos = stc.get_current_line();
        stc.set_text(&next.join("\n"));
        stc.goto_pos(stc.position_from_line(pos));
    }

    pub fn replace_all(&self) {
        let prior = self.st.borrow().find.clone();
        let Some(from) = self.ask("Replace all occurrences of", &prior) else { return };
        let Some(to) = self.ask(&format!("Replace '{from}' with"), &from) else { return };
        self.set_mode(false);
        let Some(stc) = self.editor() else { return };
        let text = stc.get_text();
        let n = text.matches(&from).count();
        if n > 0 && self.confirm(&format!("Replace {n} occurrence(s)?")) {
            stc.set_text(&text.replace(&from, &to));
        }
        self.status(&format!("{n} match(es)"));
    }

    pub fn find_in_files(&self) {
        let prior = self.st.borrow().find.clone();
        let Some(q) = self.ask("Find in files", &prior) else { return };
        let Some(root) = self.st.borrow().project.as_ref().map(|p| p.root.clone()) else { return };
        let mut hits = vec![];
        let mut stack = vec![root.clone()];
        while let Some(dir) = stack.pop() {
            for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                let (path, name) = (e.path(), e.file_name().to_string_lossy().into_owned());
                if path.is_dir() {
                    if !name.starts_with('.') && name != "target" && name != "generated" {
                        stack.push(path);
                    }
                } else if let Ok(text) = std::fs::read_to_string(&path) {
                    let file = path.strip_prefix(&root).map(|p| p.to_string_lossy().replace('\\', "/")).unwrap_or_default();
                    hits.extend(text.lines().enumerate().filter(|l| l.1.contains(&q)).take(200).map(|(i, l)| rad_core::tools::Diagnostic { level: "match".into(), message: l.trim().into(), file: file.clone(), line: i + 1, column: 1, rendered: l.into() }));
                }
            }
        }
        self.v.problems.clear();
        for h in &hits {
            self.v.problems.append(&format!("{}:{}  {}", h.file, h.line, h.message));
        }
        self.status(&format!("{} match(es) for '{q}'", hits.len()));
        let mut st = self.st.borrow_mut();
        st.diagnostics = hits;
        st.find = q;
        drop(st);
        self.v.output.set_selection(0);
        self.show_output(true);
    }

    pub fn bookmark(&self, jump: bool) {
        let Some(stc) = self.editor() else { return };
        let line = stc.get_current_line();
        if jump {
            let mut next = stc.marker_next(line + 1, 1 << BOOKMARK);
            if next < 0 {
                next = stc.marker_next(0, 1 << BOOKMARK);
            }
            if next >= 0 {
                stc.goto_pos(stc.position_from_line(next));
                stc.ensure_caret_visible();
            }
        } else if stc.marker_get(line) & (1 << BOOKMARK) != 0 {
            stc.marker_delete(line, BOOKMARK);
        } else {
            stc.marker_add(line, BOOKMARK);
        }
    }

    pub fn fill_outline(&self) {
        let Some(stc) = ({
            let st = self.st.borrow();
            st.tabs.get(st.current).filter(|t| t.key.ends_with(".rs")).map(|t| t.stc)
        }) else {
            self.v.outline.clear();
            return;
        };
        let items: Vec<(String, usize)> = stc.get_text().lines().enumerate().filter_map(|(i, l)| {
            let t = l.trim_start();
            let t = t.strip_prefix("pub(crate) ").or_else(|| t.strip_prefix("pub ")).unwrap_or(t);
            ["fn ", "struct ", "enum ", "impl ", "trait ", "mod ", "const "].iter().any(|k| t.starts_with(k)).then(|| (t.split(['(', '{', ';', ':', '=']).next().unwrap_or(t).trim().to_string(), i + 1))
        }).collect();
        if self.st.borrow().outline != items {
            self.v.outline.clear();
            for i in &items {
                self.v.outline.append(&i.0);
            }
            self.st.borrow_mut().outline = items;
        }
    }
}

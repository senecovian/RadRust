#![windows_subsystem = "windows"]

mod canvas;
mod code;
mod editor;
mod icons;
mod run;
mod views;

use rad_core::{components, design, document::{Align, Document}, model::Node, project::*, tools};
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use wxdragon::appearance::Appearance;
use wxdragon::event::WindowEventData;
use wxdragon::prelude::*;
use wxdragon::timer::Timer;
use wxdragon::widgets::property_grid::PropertyGrid;
use wxdragon::widgets::treectrl::TreeCtrl;

#[derive(Clone, Copy, PartialEq)]
pub enum Cmd {
    NewProject, OpenProject, AddForm, Save, SaveAll, Exit,
    Undo, Redo, Cut, Copy, Paste, SelectAll, Duplicate, Delete, EditItems, DefaultEvent, Comment, Complete, AlignLeft, AlignRight, AlignTop, AlignBottom, CenterH, CenterV, SameSize, Forward, Backward,
    Find, FindNext, Replace, FindFiles, GotoLine, Bookmark, NextBookmark,
    Toggle, FocusInspector, FocusPalette, ZoomIn, ZoomOut, ZoomReset, Snap, ShowOutput, Generated, ResetLayout, ClosePage, ThemeDark, ThemeLight, ThemeSystem,
    Release, Params, Build, Run, Stop, Check, Test, Clippy, Format, Startup, Revoke,
    Doctor, About,
}

use Cmd::*;

const MENUS: &[(&str, &[(Cmd, &str)])] = &[
    ("&File", &[(NewProject, "New Rust Desktop Application…\tCtrl+N"), (OpenProject, "Open Project…\tCtrl+O"), (AddForm, "New Form…"), (ClosePage, "Close Page\tCtrl+W"), (Save, "Save\tCtrl+S"), (SaveAll, "Save All\tCtrl+Shift+S"), (Exit, "Exit")]),
    ("&Edit", &[(Undo, "Undo\tCtrl+Z"), (Redo, "Redo\tCtrl+Y"), (Cut, "Cut"), (Copy, "Copy"), (Paste, "Paste"), (SelectAll, "Select All"), (Comment, "Toggle Comment\tCtrl+/"), (Complete, "Complete Code\tCtrl+Space"), (Duplicate, "Duplicate Component"), (Delete, "Delete Component"), (AlignLeft, "Align Left Edges"), (AlignRight, "Align Right Edges"), (AlignTop, "Align Top Edges"), (AlignBottom, "Align Bottom Edges"), (CenterH, "Align Horizontal Centers"), (CenterV, "Align Vertical Centers"), (SameSize, "Make Same Size"), (Forward, "Bring Forward"), (Backward, "Send Backward")]),
    ("&Search", &[(Find, "Find…\tCtrl+F"), (FindNext, "Find Next\tF3"), (Replace, "Replace…\tCtrl+H"), (FindFiles, "Find in Files…\tCtrl+Shift+F"), (Bookmark, "Toggle Bookmark\tCtrl+B"), (NextBookmark, "Next Bookmark\tF2"), (GotoLine, "Go to Line…\tCtrl+G")]),
    ("&View", &[(Toggle, "Toggle Code/Design\tF12"), (FocusInspector, "Filter Inspector\tF11"), (FocusPalette, "Search Components\tCtrl+Alt+P"), (ZoomIn, "Zoom In\tCtrl+="), (ZoomOut, "Zoom Out\tCtrl+-"), (ZoomReset, "Zoom 100%\tCtrl+0"), (Snap, "Toggle Grid Snap"), (ShowOutput, "Toggle Output"), (Generated, "View Generated Code"), (ResetLayout, "Reset Layout"), (ThemeDark, "Dark Theme"), (ThemeLight, "Light Theme"), (ThemeSystem, "System Theme")]),
    ("&Component", &[(DefaultEvent, "Create Default Event"), (EditItems, "Edit Items…")]),
    ("&Project", &[(Check, "Check"), (Release, "Toggle Release Build"), (Params, "Run Parameters…"), (Test, "Run Tests"), (Clippy, "Clippy"), (Format, "Format (cargo fmt)"), (Startup, "Set Current Form as Startup"), (Revoke, "Revoke Trust")]),
    ("&Run", &[(Build, "Build\tCtrl+F9"), (Run, "Run Without Debugging\tCtrl+Shift+F9"), (Stop, "Stop\tCtrl+F2")]),
    ("&Help", &[(Doctor, "Toolchain Doctor"), (About, "About RadRust")]),
];

const TOOLBAR: &[&[(Cmd, &str, &str)]] = &[&[(NewProject, "new", "New project"), (OpenProject, "open", "Open project"), (AddForm, "form", "New form"), (SaveAll, "save", "Save all")], &[(Undo, "undo", "Undo"), (Redo, "redo", "Redo"), (FindFiles, "find", "Find in files"), (Toggle, "toggle", "Toggle form/code (F12)")], &[(Build, "build", "Build"), (Run, "run", "Run"), (Stop, "stop", "Stop")]];
const BASE_ID: i32 = 6000;

pub fn command_id(cmd: Cmd) -> i32 {
    BASE_ID + MENUS.iter().flat_map(|m| m.1).position(|x| x.0 == cmd).unwrap_or(0) as i32
}

#[derive(Clone, Copy)]
pub struct Views {
    pub frame: Frame,
    pub tabs: Notebook,
    pub structure: TreeCtrl,
    pub structure_filter: TextCtrl,
    pub selector: StaticText,
    pub prop_filter: TextCtrl,
    pub inspector: Notebook,
    pub grid: PropertyGrid,
    pub events: ListBox,
    pub files: TreeCtrl,
    pub search: TextCtrl,
    pub palette: Notebook,
    pub outline: ListBox,
    pub output: Notebook,
    pub problems: ListBox,
    pub log: TextCtrl,
}

#[derive(Default)]
pub struct State {
    pub project: Option<Project>,
    pub docs: BTreeMap<String, Document>,
    pub tabs: Vec<editor::Tab>,
    pub current: usize,
    pub selection: Vec<String>,
    pub drag: Option<canvas::Drag>,
    pub tool: Option<&'static str>,
    pub clip: Vec<Node>,
    pub zoom: f64,
    pub scroll: (i32, i32),
    pub snap: bool,
    pub stale: bool,
    pub job: Option<run::Running>,
    pub diagnostics: Vec<tools::Diagnostic>,
    pub log: Vec<String>,
    pub find: String,
    pub outline: Vec<(String, usize)>,
    pub release: bool,
    pub params: String,
}

impl State {
    pub fn active_form(&self) -> Option<String> {
        self.tabs.get(self.current).and_then(|t| t.form.clone())
    }
}

pub struct App {
    pub v: Views,
    pub st: RefCell<State>,
    pub aui: AuiManager,
    pub layout: RefCell<String>,
    pub syncing: Cell<bool>,
    pub ticks: Cell<u32>,
    pub dark: bool,
}

pub fn config_dir() -> PathBuf {
    std::env::var_os("RADRUST_CONFIG_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("RadRust"))
}

impl App {
    pub fn with_doc<T>(&self, f: impl FnOnce(&mut Document) -> T) -> Option<T> {
        let mut st = self.st.borrow_mut();
        let name = st.active_form()?;
        st.docs.get_mut(&name).map(f)
    }

    pub fn edit<T>(&self, f: impl FnOnce(&mut Document) -> rad_core::Result<T>) -> Option<T> {
        let out = self.with_doc(f)?;
        self.st.borrow_mut().stale = true;
        match out {
            Ok(v) => Some(v),
            Err(e) => {
                self.status(&e);
                None
            }
        }
    }

    pub fn status(&self, s: &str) {
        self.v.frame.set_status_text(s, 0);
    }

    pub fn status_at(&self, x: i32, y: i32) {
        let tool = self.st.borrow().tool;
        self.status(&format!("{x}, {y}{}", tool.map(|t| format!("   placing {t} (Esc cancels)")).unwrap_or_default()));
    }

    pub fn alert(&self, message: &str) {
        self.log(message);
        MessageDialog::builder(&self.v.frame, message, "RadRust").build().show_modal();
    }

    pub fn confirm(&self, message: &str) -> bool {
        MessageDialog::builder(&self.v.frame, message, "RadRust").with_style(MessageDialogStyle::YesNo).build().show_modal() == ID_YES
    }

    pub fn ask(&self, message: &str, default: &str) -> Option<String> {
        let d = TextEntryDialog::builder(&self.v.frame, message, "RadRust").with_default_value(default).build();
        (d.show_modal() == ID_OK).then(|| d.get_value()).flatten().filter(|s| !s.trim().is_empty())
    }

    pub fn log(&self, line: &str) {
        self.st.borrow_mut().log.push(line.into());
        self.v.log.append_text(&format!("{line}\n"));
    }

    pub fn show_output(&self, show: bool) {
        self.aui.set_pane_shown("output", show);
        self.aui.update();
    }

    pub fn place(&self, kind: &'static str, x: i32, y: i32) {
        let snap = self.st.borrow().snap;
        let id = self.edit(|d| {
            let mut target = design::hit(&d.form, &[], x, y).map_or_else(|| d.form.root.clone(), |h| h.0);
            while !d.form.node(&target).and_then(|n| components::find(&n.kind)).is_some_and(|c| c.container) {
                target = d.form.parent_of(&target).map_or_else(|| d.form.root.clone(), |p| p.id.clone());
            }
            let r = design::bounds(&d.form).into_iter().find(|b| b.0 == target).map_or([0; 4], |b| b.1);
            d.add(kind, &target, (design::snap(x - r[0], snap), design::snap(y - r[1], snap)))
        });
        let mut st = self.st.borrow_mut();
        st.tool = None;
        st.selection = id.into_iter().collect();
        st.stale = true;
        drop(st);
        self.refresh_canvas();
    }

    pub fn refresh_canvas(&self) {
        let st = self.st.borrow();
        if let Some(c) = st.tabs.get(st.current).and_then(|t| t.canvas) {
            drop(st);
            c.refresh(false, None);
        }
    }

    pub fn select(&self, ids: Vec<String>) {
        self.st.borrow_mut().selection = ids;
        self.st.borrow_mut().stale = true;
    }

    pub fn canvas_key(&self, key: i32, ctrl: bool, shift: bool) -> bool {
        let sel = self.st.borrow().selection.clone();
        let step = if shift { design::GRID } else { 1 };
        let arrow = match key {
            WXK_LEFT => Some((-step, 0)),
            WXK_RIGHT => Some((step, 0)),
            WXK_UP => Some((0, -step)),
            WXK_DOWN => Some((0, step)),
            _ => None,
        };
        if let Some((dx, dy)) = arrow {
            self.edit(|d| d.move_by(&sel, dx, dy, false));
        } else if key == WXK_DELETE {
            self.command(Delete);
        } else if key == WXK_ESCAPE {
            let mut st = self.st.borrow_mut();
            st.drag = None;
            st.tool = None;
        } else if ctrl && (key == 'C' as i32 || key == 'X' as i32) {
            let clip = self.with_doc(|d| d.copy(&sel)).unwrap_or_default();
            self.st.borrow_mut().clip = clip;
            if key == 'X' as i32 {
                self.command(Delete);
            }
        } else if ctrl && key == 'V' as i32 {
            let clip = self.st.borrow().clip.clone();
            let parent = self.with_doc(|d| sel.first().and_then(|i| d.form.parent_of(i)).map_or_else(|| d.form.root.clone(), |p| p.id.clone()));
            if let Some(ids) = parent.and_then(|p| self.edit(|d| d.paste(&clip, &p))) {
                self.select(ids);
            }
        } else if ctrl && key == 'D' as i32 {
            self.command(Duplicate);
        } else {
            return false;
        }
        self.refresh_canvas();
        true
    }

    pub fn arm(&self, kind: Option<&'static str>) {
        self.st.borrow_mut().tool = kind;
        match kind.and_then(components::find) {
            Some(c) => self.status(&format!("{}: click the form to place it (Esc cancels)", c.label)),
            None => self.status("Selection tool"),
        }
    }

    fn place_in_selection(&self, kind: &'static str) {
        let target = self.st.borrow().selection.first().cloned();
        let at = self.with_doc(|d| {
            let r = design::bounds(&d.form).into_iter().find(|b| Some(&b.0) == target.as_ref()).map_or([0; 4], |b| b.1);
            (r[0] + 16, r[1] + 16)
        });
        if let Some((x, y)) = at {
            self.place(kind, x, y);
        }
    }

    fn drop_tool(&self, kind: &'static str, screen: Point) {
        let canvas = {
            let st = self.st.borrow();
            st.tabs.get(st.current).filter(|t| t.design).and_then(|t| t.canvas)
        };
        if let (Some(c), Some(app)) = (canvas, self.rc()) {
            let q = c.screen_to_client(screen);
            let size = c.get_client_size();
            if q.x >= 0 && q.y >= 0 && q.x < size.width && q.y < size.height {
                canvas::drop_at(&app, &c, kind, q);
            }
        }
    }

    fn align(&self, how: Align) {
        let sel = self.st.borrow().selection.clone();
        self.edit(|d| d.align(&sel, how));
    }

    pub fn command(&self, cmd: Cmd) {
        let sel = self.st.borrow().selection.clone();
        match cmd {
            NewProject => self.new_project(),
            OpenProject => {
                let d = DirDialog::builder(&self.v.frame, "Open a Cargo project folder", "").build();
                if d.show_modal() == ID_OK
                    && let Some(p) = d.get_path()
                {
                    self.open_project(Path::new(&p));
                }
            }
            AddForm => self.add_form(),
            Save | SaveAll => {
                self.save_all();
            }
            Exit => {
                self.v.frame.close(false);
            }
            Undo => self.history(true),
            Cut | Copy | Paste | SelectAll => self.clipboard(cmd),
            EditItems => self.edit_items(),
            DefaultEvent => {
                if let Some(id) = sel.first() {
                    self.default_event(id);
                }
            }
            Comment => self.toggle_comment(),
            Complete => self.complete(true),
            Replace => self.replace_all(),
            FindFiles => self.find_in_files(),
            Bookmark => self.bookmark(false),
            NextBookmark => self.bookmark(true),
            ClosePage => self.close_page(),
            ThemeDark | ThemeLight | ThemeSystem => {
                let name = match cmd { ThemeDark => "dark", ThemeLight => "light", _ => "system" };
                let _ = std::fs::create_dir_all(config_dir()).and_then(|_| std::fs::write(config_dir().join("theme.txt"), name));
                self.alert("The theme applies the next time RadRust starts.");
            }
            Release => {
                let on = !self.st.borrow().release;
                self.st.borrow_mut().release = on;
                self.status(if on { "Release build" } else { "Debug build" });
                self.v.frame.set_status_text(if on { "Windows x64 MSVC · release" } else { "Windows x64 MSVC · debug" }, 1);
            }
            Params => {
                let prior = self.st.borrow().params.clone();
                let d = TextEntryDialog::builder(&self.v.frame, "Command line parameters for Run", "RadRust").with_default_value(&prior).build();
                if d.show_modal() == ID_OK {
                    self.st.borrow_mut().params = d.get_value().unwrap_or_default();
                }
            }
            Redo => self.history(false),
            Duplicate => {
                let ids = self.edit(|d| {
                    let parent = sel.first().and_then(|i| d.form.parent_of(i)).map(|p| p.id.clone()).ok_or("select a component")?;
                    let clip = d.copy(&sel);
                    d.paste(&clip, &parent)
                });
                if let Some(ids) = ids {
                    self.select(ids);
                }
            }
            Delete => {
                self.edit(|d| d.remove(&sel));
                self.select(vec![]);
            }
            AlignLeft => self.align(Align::Left),
            AlignRight => self.align(Align::Right),
            AlignTop => self.align(Align::Top),
            AlignBottom => self.align(Align::Bottom),
            CenterH => self.align(Align::CenterH),
            CenterV => self.align(Align::CenterV),
            SameSize => self.align(Align::SameSize),
            Forward | Backward => {
                if let Some(id) = sel.first() {
                    self.edit(|d| d.reorder(id, if cmd == Forward { 1 } else { -1 }));
                }
            }
            Find => self.find(true),
            FindNext => self.find(false),
            GotoLine => {
                if let Some(n) = self.ask("Line number", "1").and_then(|s| s.trim().parse::<i32>().ok()) {
                    self.goto(n.max(1) as usize, 1);
                }
            }
            Toggle => self.toggle_mode(),
            FocusInspector => {
                self.v.prop_filter.set_focus();
            }
            FocusPalette => {
                self.v.search.set_focus();
            }
            ZoomIn | ZoomOut | ZoomReset => {
                let mut st = self.st.borrow_mut();
                st.zoom = match cmd {
                    ZoomIn => (st.zoom * 1.25).min(4.0),
                    ZoomOut => (st.zoom / 1.25).max(0.25),
                    _ => 1.0,
                };
                if cmd == ZoomReset {
                    st.scroll = (0, 0);
                }
                drop(st);
                self.refresh_canvas();
            }
            Snap => {
                let on = !self.st.borrow().snap;
                self.st.borrow_mut().snap = on;
                self.status(if on { "Grid snap on" } else { "Grid snap off" });
            }
            ShowOutput => self.show_output(!self.aui.is_pane_shown("output")),
            Generated => {
                let name = self.st.borrow().active_form();
                if let Some(n) = name {
                    self.save_all();
                    self.open_file(&generated_path(&n));
                }
            }
            ResetLayout => {
                let layout = self.layout.borrow().clone();
                self.aui.load_perspective(&layout, true);
            }
            Build => self.cargo(run::Kind::Build { then_run: false }),
            Run => self.cargo(run::Kind::Build { then_run: true }),
            Check => self.cargo(run::Kind::Tool(vec!["check", "--message-format=json"])),
            Test => self.cargo(run::Kind::Tool(vec!["test"])),
            Clippy => self.cargo(run::Kind::Tool(vec!["clippy", "--all-targets", "--message-format=json"])),
            Format => self.cargo(run::Kind::Tool(vec!["fmt", "--all"])),
            Stop => self.stop(),
            Startup => {
                let name = self.st.borrow().active_form();
                if let Some(n) = name {
                    self.save_all();
                    let r = self.st.borrow_mut().project.as_mut().map(|p| p.set_startup(&n));
                    match r {
                        Some(Err(e)) => self.alert(&e),
                        _ => {
                            self.reload_clean();
                            self.status(&format!("{n} is now the startup form"));
                        }
                    }
                }
            }
            Revoke => self.set_trust(false),
            Doctor => {
                self.show_output(true);
                self.log(&tools::doctor());
            }
            About => self.alert(concat!("RadRust ", env!("CARGO_PKG_VERSION"), "\nVisual Rust desktop development with wxDragon. Unsigned development build.")),
        }
        self.refresh_canvas();
    }

    fn clipboard(&self, cmd: Cmd) {
        if let Some(stc) = self.editor() {
            match cmd {
                Cut => stc.cut(),
                Copy => stc.copy(),
                Paste => stc.paste(),
                _ => stc.select_all(),
            }
        } else if cmd == SelectAll {
            let ids = self.with_doc(|d| d.form.nodes.iter().filter(|n| n.id != d.form.root).map(|n| n.id.clone()).collect()).unwrap_or_default();
            self.select(ids);
        } else {
            self.canvas_key(match cmd { Cut => 'X', Copy => 'C', _ => 'V' } as i32, true, false);
        }
    }

    fn edit_items(&self) {
        let ids = self.st.borrow().selection.clone();
        let Some(Some((items, kind))) = self.with_doc(|d| ids.first().and_then(|i| d.form.node(i)).map(|n| (n.props.get("items").and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>().join("|")).unwrap_or_default(), n.kind.clone()))) else { return };
        if components::find(&kind).and_then(|c| c.prop("items")).is_none() {
            return self.status("This component has no items");
        }
        let d = TextEntryDialog::builder(&self.v.frame, "Items separated by |  (menus and trees use Parent/Child paths)", "Items Editor").with_default_value(&items).build();
        if d.show_modal() == ID_OK {
            self.property_changed("items", &d.get_value().unwrap_or_default());
        }
    }

    fn history(&self, back: bool) {
        let in_code = {
            let st = self.st.borrow();
            st.tabs.get(st.current).filter(|t| !t.design).map(|t| t.stc)
        };
        if let Some(stc) = in_code {
            if back { stc.undo() } else { stc.redo() }
            return;
        }
        let Some((before, after)) = self.with_doc(|d| {
            let before = d.form.clone();
            if back { d.undo() } else { d.redo() };
            (before, d.form.clone())
        }) else {
            return;
        };
        self.sync_code(&before, &after);
        self.st.borrow_mut().selection.retain(|i| after.node(i).is_some());
        self.st.borrow_mut().stale = true;
    }

    fn new_project(&self) {
        let d = DirDialog::builder(&self.v.frame, "Choose the parent folder", "").build();
        if d.show_modal() != ID_OK {
            return;
        }
        let Some(parent) = d.get_path() else { return };
        let Some(name) = self.ask("Application name", "Greeter") else { return };
        if name.contains(['/', '\\', ':']) || name.contains("..") {
            return self.alert("The application name cannot contain path separators.");
        }
        self.create_project(&Path::new(&parent).join(name.trim()));
    }

    pub fn create_project(&self, dir: &Path) {
        let name = dir.file_name().and_then(|n| n.to_str()).unwrap_or("app").to_string();
        match Project::create(dir, &name) {
            Ok(_) => {
                self.open_project(dir);
                self.set_trust(true);
            }
            Err(e) => self.alert(&e),
        }
    }

    fn add_form(&self) {
        if self.st.borrow().project.is_none() {
            return;
        }
        let Some(name) = self.ask("Form name (PascalCase)", "SettingsDialog") else { return };
        self.save_all();
        let r = self.st.borrow_mut().project.as_mut().map(|p| p.add_form(name.trim()));
        match r {
            Some(Ok(_)) => {
                let root = self.st.borrow().project.as_ref().map(|p| p.root.clone());
                if let Some(r) = root {
                    self.open_project(&r);
                    self.open_file(&form_path(name.trim()));
                }
            }
            Some(Err(e)) => self.alert(&e),
            None => {}
        }
    }

    fn trusted_list(&self) -> Vec<String> {
        std::fs::read_to_string(config_dir().join("trusted.txt")).unwrap_or_default().lines().map(str::to_string).collect()
    }

    pub fn trusted(&self) -> bool {
        let Some(root) = self.st.borrow().project.as_ref().map(|p| p.root.display().to_string()) else { return false };
        self.trusted_list().contains(&root)
    }

    pub fn set_trust(&self, on: bool) {
        let Some(root) = self.st.borrow().project.as_ref().map(|p| p.root.display().to_string()) else { return };
        let mut list = self.trusted_list();
        list.retain(|l| *l != root);
        if on {
            list.push(root);
        }
        let _ = std::fs::create_dir_all(config_dir()).and_then(|_| std::fs::write(config_dir().join("trusted.txt"), list.join("\n")));
    }

    fn tick(&self) {
        let n = self.ticks.get().wrapping_add(1);
        self.ticks.set(n);
        if n.is_multiple_of(10) {
            self.fill_outline();
        }
        if std::mem::take(&mut self.st.borrow_mut().stale) {
            views::refresh(self, &self.v);
            self.update_title();
            self.refresh_canvas();
        }
        self.poll_job();
        if n.is_multiple_of(50) {
            self.check_external();
            self.update_title();
        }
        if n.is_multiple_of(750) {
            self.autosave();
        }
    }
}

fn pane(name: &str, caption: &str) -> wxdragon::widgets::aui_manager::PaneInfo {
    wxdragon::widgets::aui_manager::PaneInfo::new().with_name(name).with_caption(caption).close_button(false)
}

fn stack(parent: &Frame, rows: impl FnOnce(&Panel, &BoxSizer)) -> Panel {
    let p = Panel::builder(parent).build();
    let s = BoxSizer::builder(Orientation::Vertical).build();
    rows(&p, &s);
    p.set_sizer(s, true);
    p
}

fn build_ui(dark: bool) -> Rc<App> {
    let frame = Frame::builder().with_title("RadRust").with_size(Size::new(1600, 960)).build();
    let mut ids = vec![];
    let mut builder = MenuBar::builder();
    for (title, items) in MENUS {
        let menu = Menu::builder().build();
        for (cmd, label) in *items {
            menu.append(BASE_ID + ids.len() as i32, label, "", ItemKind::Normal);
            ids.push(*cmd);
        }
        builder = builder.append(menu, title);
    }
    frame.set_menu_bar(builder.build());
    frame.create_status_bar(2, 0, -1, "status");
    frame.set_status_text("Windows x64 MSVC · debug", 1);
    if let Some(bar) = frame.create_tool_bar(None, -1) {
        for (g, group) in TOOLBAR.iter().enumerate() {
            if g > 0 {
                bar.add_separator();
            }
            for (cmd, art, tip) in *group {
                bar.add_tool_bundle(command_id(*cmd), tip, &icons::icon(art, 24, dark), tip);
            }
        }
        bar.realize();
    }

    let palette_panel = Panel::builder(&frame).build();
    let palette = Notebook::builder(&palette_panel).build();
    let mut buttons: Vec<(BitmapButton, Option<&'static str>)> = vec![];
    let size = palette_panel.from_dip_int(26);
    for (group, title) in components::GROUPS {
        let page = Panel::builder(&palette).build();
        let row = BoxSizer::builder(Orientation::Horizontal).build();
        let entries = std::iter::once((None, "pointer", "Selection tool")).chain(components::palette().filter(|c| c.group == *group).map(|c| (Some(c.kind), c.kind, c.label)));
        for (kind, art, label) in entries {
            if let Some(bitmap) = icons::icon(art, 26, dark).get_bitmap(Size::new(size, size)) {
                let b = BitmapButton::builder(&page).with_bitmap(Some(bitmap)).build();
                b.set_tooltip(label);
                b.set_accessibility_label(label);
                row.add(&b, 0, SizerFlag::All, 1);
                buttons.push((b, kind));
            }
        }
        page.set_sizer(row, true);
        palette.add_page(&page, title, *group == components::Group::Standard, None);
    }
    let search = TextCtrl::builder(&palette_panel).with_style(TextCtrlStyle::ProcessEnter).build();
    search.set_accessibility_label("Search components");
    search.set_min_size(Size::new(palette_panel.from_dip_int(160), -1));
    let hint = StaticText::builder(&palette_panel).with_label("Find component").build();
    search.set_tooltip("Type a component name and press Enter");
    let top = BoxSizer::builder(Orientation::Horizontal).build();
    top.add(&palette, 1, SizerFlag::Expand, 0);
    top.add(&hint, 0, SizerFlag::AlignCenterVertical | SizerFlag::Left, 8);
    top.add(&search, 0, SizerFlag::AlignCenterVertical | SizerFlag::All, 6);
    palette_panel.set_sizer(top, true);

    let mut structure = None;
    let structure_panel = stack(&frame, |p, s| {
        let f = TextCtrl::builder(p).build();
        f.set_accessibility_label("Filter structure");
        f.set_tooltip("Filter components");
        let t = TreeCtrl::builder(p).build();
        t.set_accessibility_label("Structure");
        s.add(&f, 0, SizerFlag::Expand, 0);
        s.add(&t, 1, SizerFlag::Expand, 0);
        structure = Some((f, t));
    });
    let mut insp = None;
    let inspector_panel = stack(&frame, |p, s| {
        let selector = StaticText::builder(p).with_label("").build();
        let filter = TextCtrl::builder(p).build();
        filter.set_accessibility_label("Filter properties");
        filter.set_tooltip("Filter properties");
        let book = Notebook::builder(p).build();
        let grid = PropertyGrid::builder(&book).build();
        let events = ListBox::builder(&book).build();
        events.set_accessibility_label("Events");
        book.add_page(&grid, "Properties", true, None);
        book.add_page(&events, "Events", false, None);
        s.add(&selector, 0, SizerFlag::Expand | SizerFlag::All, 4);
        s.add(&filter, 0, SizerFlag::Expand, 0);
        s.add(&book, 1, SizerFlag::Expand, 0);
        insp = Some((selector, filter, book, grid, events));
    });
    let files = TreeCtrl::builder(&frame).build();
    let outline = ListBox::builder(&frame).build();
    outline.set_accessibility_label("Code explorer");
    let tabs = Notebook::builder(&frame).build();
    let mut out = None;
    let output_pane = stack(&frame, |p, s| {
        let book = Notebook::builder(p).build();
        let problems = ListBox::builder(&book).build();
        let log = TextCtrl::builder(&book).with_style(TextCtrlStyle::MultiLine | TextCtrlStyle::ReadOnly).build();
        book.add_page(&problems, "Messages", false, None);
        book.add_page(&log, "Output", true, None);
        s.add(&book, 1, SizerFlag::Expand, 0);
        out = Some((book, problems, log));
    });
    let ((structure_filter, structure), (selector, prop_filter, inspector, grid, events), (output, problems, log)) = (structure.unwrap(), insp.unwrap(), out.unwrap());

    let aui = AuiManager::builder(&frame).build();
    let dip = |v| frame.from_dip_int(v);
    aui.add_pane_with_info(&palette_panel, pane("palette", "").top().layer(2).caption_visible(false).pane_border(false).best_size(dip(900), dip(62)).min_size(dip(300), dip(62)).resizable(false));
    aui.add_pane_with_info(&structure_panel, pane("structure", "Object Tree").left().layer(1).position(0).best_size(dip(300), dip(260)).min_size(dip(180), dip(100)));
    aui.add_pane_with_info(&inspector_panel, pane("inspector", "Object Inspector").left().layer(1).position(1).best_size(dip(300), dip(520)).min_size(dip(180), dip(150)));
    aui.add_pane_with_info(&files, pane("project", "Project Inspector").right().layer(1).position(0).best_size(dip(250), dip(420)).min_size(dip(140), dip(100)));
    aui.add_pane_with_info(&outline, pane("outline", "Code Explorer").right().layer(1).position(1).best_size(dip(250), dip(300)).min_size(dip(140), dip(100)));
    aui.add_pane_with_info(&output_pane, pane("output", "Messages").bottom().best_size(dip(600), dip(200)).min_size(dip(200), dip(80)).hide());
    aui.add_pane_with_info(&tabs, pane("document", "").center_pane());
    aui.update();

    let v = Views { frame, tabs, structure, structure_filter, selector, prop_filter, inspector, grid, events, files, search, palette, outline, output, problems, log };
    let app = Rc::new(App { v, st: RefCell::new(State { zoom: 1.0, snap: true, ..Default::default() }), layout: RefCell::new(aui.save_perspective()), aui, syncing: Cell::new(false), ticks: Cell::new(0), dark });

    for (b, kind) in buttons {
        let a = app.clone();
        b.on_click(move |_| a.arm(kind));
        let a = app.clone();
        b.on_mouse_left_double_click(move |e| {
            e.skip(true);
            if let Some(kind) = kind {
                a.place_in_selection(kind);
            }
        });
        let a = app.clone();
        b.on_mouse_left_up(move |e| {
            if let (Some(kind), WindowEventData::MouseButton(m)) = (kind, &e)
                && let Some(p) = m.get_position()
            {
                a.drop_tool(kind, b.client_to_screen(p));
            }
            e.skip(true);
        });
    }
    let a = app.clone();
    frame.on_menu(move |e| {
        if let Some(cmd) = usize::try_from(e.get_id() - BASE_ID).ok().and_then(|i| ids.get(i).copied()) {
            a.command(cmd);
        } else {
            e.skip(true);
        }
    });
    wire(&app);
    app
}

thread_local! {
    pub static APP: RefCell<Option<Rc<App>>> = const { RefCell::new(None) };
    static KEEP: RefCell<Vec<Box<dyn std::any::Any>>> = RefCell::new(Vec::new());
}

fn item_data(tree: &TreeCtrl) -> Option<String> {
    let item = tree.get_selection()?;
    tree.get_custom_data_direct(&item)?.downcast_ref::<String>().cloned()
}

fn wire(app: &Rc<App>) {
    let v = app.v;
    let a = app.clone();
    v.search.on_text_enter(move |_| {
        let q = a.v.search.get_value();
        match components::palette().find(|c| !q.is_empty() && c.matches(&q)) {
            Some(c) => a.arm(Some(c.kind)),
            None => a.status("No component matches"),
        }
    });
    let a = app.clone();
    v.outline.on_mouse_left_double_click(move |e| {
        e.skip(true);
        let line = a.v.outline.get_selection().and_then(|i| a.st.borrow().outline.get(i as usize).map(|x| x.1));
        if let Some(line) = line {
            a.goto(line, 1);
        }
    });
    let a = app.clone();
    v.structure.on_selection_changed(move |_| {
        if !a.syncing.get()
            && let Some(id) = item_data(&a.v.structure)
        {
            a.st.borrow_mut().selection = vec![id];
            a.st.borrow_mut().stale = true;
        }
    });
    let a = app.clone();
    v.structure_filter.on_text_updated(move |_| a.st.borrow_mut().stale = true);
    let a = app.clone();
    v.prop_filter.on_text_updated(move |_| a.st.borrow_mut().stale = true);
    let a = app.clone();
    v.grid.on_changed(move |e| {
        if !a.syncing.get()
            && let Some(name) = e.property_name()
        {
            let value = a.v.grid.get_value_as_string(&name).unwrap_or_default();
            a.property_changed(&name, &value);
        }
    });
    let a = app.clone();
    v.events.on_mouse_left_double_click(move |e| {
        e.skip(true);
        let row = a.v.events.get_string_selection().and_then(|s| s.split_once(':').map(|x| x.0.to_string()));
        let id = a.st.borrow().selection.first().cloned();
        if let (Some(event), Some(id)) = (row, id) {
            a.handle_event(&id, &event);
        }
    });
    let a = app.clone();
    v.files.on_item_activated(move |_| {
        if let Some(rel) = item_data(&a.v.files)
            && !rel.is_empty()
        {
            a.open_file(&rel);
        }
    });
    let a = app.clone();
    v.problems.on_mouse_left_double_click(move |e| {
        e.skip(true);
        if let Some(i) = a.v.problems.get_selection() {
            a.open_diagnostic(i as usize);
        }
    });
    let a = app.clone();
    v.tabs.on_page_changed(move |e| {
        if !a.syncing.get()
            && let Some(i) = e.get_selection()
        {
            a.activate(i.max(0) as usize);
        }
    });
    let a = app.clone();
    v.frame.on_close(move |e| {
        if a.dirty() {
            let d = MessageDialog::builder(&a.v.frame, "Save changes before closing?", "RadRust").with_style(MessageDialogStyle::YesNo | MessageDialogStyle::Cancel).build();
            let answer = d.show_modal();
            if answer == ID_CANCEL || (answer == ID_YES && !a.save_all()) {
                if let WindowEventData::General(ev) = &e {
                    ev.veto();
                }
                return;
            }
        }
        a.stop();
        a.aui.uninit();
        e.skip(true);
    });
    let timer = Timer::new(&v.frame);
    let a = app.clone();
    timer.on_tick(move |_| a.tick());
    timer.start(40, false);
    KEEP.with(|k| k.borrow_mut().push(Box::new(timer)));
}

fn main() {
    run::prepare_env();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let theme = std::fs::read_to_string(config_dir().join("theme.txt")).unwrap_or_else(|_| "dark".into());
    let result = wxdragon::main(move |_| {
        let (appearance, dark) = match theme.trim() {
            "light" => (Appearance::Light, false),
            "system" => (Appearance::System, wxdragon::appearance::is_system_dark_mode()),
            _ => (Appearance::Dark, true),
        };
        wxdragon::app::set_appearance(appearance);
        let app = build_ui(dark);
        APP.with(|a| *a.borrow_mut() = Some(app.clone()));
        app.v.frame.centre();
        app.v.frame.show(true);
        match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
            ["--new", dir] => app.create_project(Path::new(dir)),
            [path] => app.open_project(Path::new(path)),
            _ => app.status("File → New Rust Desktop Application to begin"),
        }
    });
    if let Err(e) = result {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

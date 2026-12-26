use crate::App;
use rad_core::{components, design::{self, Hit, Rect}, model::{Form, Node}};
use std::rc::Rc;
use wxdragon::dc::{AutoBufferedPaintDC, BrushStyle, DeviceContext, PenStyle};
use wxdragon::event::WindowEventData;
use wxdragon::prelude::*;

const TITLE: i32 = 28;
const TAB_WIDTH: i32 = 84;
const ACCENT: Colour = Colour::rgb(59, 142, 234);

#[derive(Clone, Copy, PartialEq)]
pub enum DragKind {
    Window,
    Move,
    Resize((i8, i8)),
    Marquee,
}

#[derive(Clone, Copy)]
pub struct Drag {
    pub start: (i32, i32),
    pub now: (i32, i32),
    pub kind: DragKind,
    pub active: bool,
}

fn scale(canvas: &Panel, zoom: f64) -> f64 {
    canvas.from_dip_int(1000) as f64 / 1000.0 * zoom
}

fn origin(canvas: &Panel, app: &App) -> (i32, i32) {
    let st = app.st.borrow();
    (canvas.from_dip_int(20) + st.scroll.0, canvas.from_dip_int(20) + st.scroll.1)
}

fn chrome(app: &App) -> (i32, i32) {
    let form = app.st.borrow().active_form();
    app.preview.borrow().shot.as_ref().filter(|s| Some(&s.form) == form.as_ref()).map_or((0, TITLE), |s| s.offset())
}

fn to_form(canvas: &Panel, app: &App, p: Point) -> (i32, i32) {
    let zoom = app.st.borrow().zoom;
    let (s, o, c) = (scale(canvas, zoom), origin(canvas, app), chrome(app));
    (((p.x - o.0) as f64 / s - c.0 as f64).round() as i32, ((p.y - o.1) as f64 / s - c.1 as f64).round() as i32)
}

fn hit_at(app: &App, form: &Form, selected: &[String], x: i32, y: i32) -> Option<(String, Hit)> {
    design::hit_in(form, &app.rects(form), selected, x, y)
}

fn pos(e: &WindowEventData) -> Option<Point> {
    match e {
        WindowEventData::MouseButton(m) => m.get_position(),
        WindowEventData::MouseMotion(m) => m.get_position(),
        _ => None,
    }
}

pub fn attach(app: &Rc<App>, canvas: Panel) {
    canvas.set_background_style(BackgroundStyle::Paint);
    canvas.set_style_raw(canvas.get_style_raw() | 0x0004_0000);
    canvas.set_accessibility_label("Form designer");
    let a = app.clone();
    canvas.on_paint(move |_| paint(&a, &canvas));
    let a = app.clone();
    canvas.on_size(move |e| {
        canvas.refresh(false, None);
        e.skip(true);
    });
    let a2 = a.clone();
    canvas.on_mouse_left_down(move |e| {
        if let Some(p) = pos(&e) {
            press(&a2, &canvas, p);
        }
    });
    let a = app.clone();
    canvas.on_mouse_motion(move |e| {
        if let Some(p) = pos(&e) {
            motion(&a, &canvas, p);
        }
        e.skip(true);
    });
    let a = app.clone();
    canvas.on_mouse_left_up(move |e| {
        if let Some(p) = pos(&e) {
            motion(&a, &canvas, p);
        }
        release(&a, &canvas);
    });
    let a = app.clone();
    canvas.on_mouse_left_double_click(move |e| {
        if let Some(p) = pos(&e) {
            let (x, y) = to_form(&canvas, &a, p);
            let hit = a.with_doc(|d| hit_at(&a, &d.form, &[], x, y));
            if let Some(Some((id, _))) = hit {
                a.default_event(&id);
            }
        }
    });
    let a = app.clone();
    canvas.on_mouse_right_down(move |e| {
        if let Some(p) = pos(&e) {
            context_menu(&a, &canvas, p);
        }
    });
    let a = app.clone();
    canvas.on_key_down(move |e| {
        if let WindowEventData::Keyboard(k) = &e
            && !a.canvas_key(k.get_key_code().unwrap_or(0), k.control_down(), k.shift_down())
        {
            e.skip(true);
        }
    });
    let a = app.clone();
    canvas.on_mouse_wheel(move |e| {
        let WindowEventData::General(ev) = e else { return };
        let delta = MouseEventData::new(ev).get_wheel_rotation().signum();
        let mut st = a.st.borrow_mut();
        if wxdragon::utils::get_key_state(WXK_CONTROL) {
            st.zoom = (st.zoom * if delta > 0 { 1.1 } else { 1.0 / 1.1 }).clamp(0.25, 4.0);
        } else if wxdragon::utils::get_key_state(WXK_SHIFT) {
            st.scroll.0 += delta * 48;
        } else {
            st.scroll.1 += delta * 48;
        }
        drop(st);
        canvas.refresh(false, None);
    });
}

fn context_menu(app: &Rc<App>, canvas: &Panel, p: Point) {
    let (x, y) = to_form(canvas, app, p);
    let hit = app.with_doc(|d| hit_at(app, &d.form, &[], x, y).map(|h| h.0)).flatten();
    if let Some(id) = hit
        && !app.st.borrow().selection.contains(&id)
    {
        app.select(vec![id]);
    }
    canvas.refresh(false, None);
    let mut menu = Menu::builder().build();
    use crate::Cmd::*;
    for (cmd, label) in [(Some(DefaultEvent), "Create Default Event"), (Some(EditItems), "Edit Items…"), (None, ""), (Some(Cut), "Cut"), (Some(Copy), "Copy"), (Some(Paste), "Paste"), (Some(Duplicate), "Duplicate"), (Some(Delete), "Delete"), (None, ""), (Some(AlignLeft), "Align Left"), (Some(AlignTop), "Align Top"), (Some(SameSize), "Same Size"), (Some(Forward), "Bring Forward"), (Some(Backward), "Send Backward"), (None, ""), (Some(Generated), "View Generated Code")] {
        match cmd {
            Some(c) => {
                menu.append(crate::command_id(c), label, "", ItemKind::Normal);
            }
            None => menu.append_separator(),
        }
    }
    canvas.popup_menu(&mut menu, None);
}

pub fn drop_at(app: &Rc<App>, canvas: &Panel, kind: &'static str, p: Point) {
    let (x, y) = to_form(canvas, app, p);
    app.place(kind, x, y);
}

fn press(app: &Rc<App>, canvas: &Panel, p: Point) {
    canvas.set_focus();
    let (x, y) = to_form(canvas, app, p);
    let tool = app.st.borrow().tool;
    if let Some(kind) = tool {
        app.place(kind, x, y);
        return;
    }
    let native: Option<(String, usize)> = app.preview.borrow().shot.as_ref().and_then(|s| s.tabs.iter().find(|t| x >= t.2[0] && x < t.2[0] + t.2[2] && y >= t.2[1] && y < t.2[1] + t.2[3]).map(|t| (t.0.clone(), t.1)));
    let tab_click = native.filter(|_| cfg!(windows)).map(|t| (t.0, t.1 as i32)).or_else(|| {
        app.with_doc(|d| {
            let (id, _) = hit_at(app, &d.form, &[], x, y)?;
            let n = d.form.node(&id).filter(|n| n.kind == "wx.notebook" && !cfg!(windows))?;
            let r = app.rects(&d.form).into_iter().find(|b| b.0 == id)?.1;
            let i = (x - r[0] - 2) / TAB_WIDTH;
            (y - r[1] < design::TAB_BAR && i >= 0 && (i as usize) < n.children.len()).then_some((id, i))
        }).flatten()
    });
    if let Some((id, i)) = tab_click {
        app.edit(|d| d.set_prop(std::slice::from_ref(&id), "selection", i.into()));
        app.select(vec![id]);
        return canvas.refresh(false, None);
    }
    let selected = app.st.borrow().selection.clone();
    let Some((hit, root)) = app.with_doc(|d| (hit_at(app, &d.form, &selected, x, y), d.form.root.clone())) else { return };
    let width = app.with_doc(|d| design::client_size(&d.form).0).unwrap_or(0);
    if hit.is_none() && y < 0 && y >= -chrome(app).1 && x >= 0 && x < width {
        let mut st = app.st.borrow_mut();
        st.selection = vec![root];
        st.drag = Some(Drag { start: (p.x, p.y), now: (p.x, p.y), kind: DragKind::Window, active: false });
        st.stale = true;
        drop(st);
        if !canvas.has_capture() {
            canvas.capture_mouse();
        }
        return;
    }
    let multi = wxdragon::utils::get_key_state(WXK_CONTROL) || wxdragon::utils::get_key_state(WXK_SHIFT);
    let mut st = app.st.borrow_mut();
    let kind = match hit {
        Some((_, Hit::Handle(hx, hy))) => Some(DragKind::Resize((hx, hy))),
        Some((id, Hit::Node)) if id != root => {
            if multi {
                match st.selection.iter().position(|s| *s == id) {
                    Some(i) => drop(st.selection.remove(i)),
                    None => st.selection.push(id),
                }
                st.selection.retain(|s| *s != root);
            } else if !st.selection.contains(&id) {
                st.selection = vec![id];
            }
            Some(DragKind::Move)
        }
        Some((id, _)) => {
            st.selection = vec![id];
            Some(DragKind::Marquee)
        }
        None => {
            st.selection = vec![root];
            None
        }
    };
    st.drag = kind.map(|kind| Drag { start: (x, y), now: (x, y), kind, active: false });
    st.stale = true;
    drop(st);
    if kind.is_some() && !canvas.has_capture() {
        canvas.capture_mouse();
    }
    canvas.refresh(false, None);
}

fn motion(app: &Rc<App>, canvas: &Panel, p: Point) {
    let (x, y) = to_form(canvas, app, p);
    {
        let mut st = app.st.borrow_mut();
        if let Some(d) = st.drag.as_mut().filter(|d| d.kind == DragKind::Window) {
            let (dx, dy) = (p.x - d.now.0, p.y - d.now.1);
            d.now = (p.x, p.y);
            st.scroll = (st.scroll.0 + dx, st.scroll.1 + dy);
            drop(st);
            canvas.refresh(false, None);
            return;
        }
        let Some(d) = st.drag.as_mut() else {
            drop(st);
            app.status_at(x, y);
            return;
        };
        d.now = (x, y);
        d.active |= (x - d.start.0).abs() > 3 || (y - d.start.1).abs() > 3;
        if !d.active {
            return;
        }
    }
    canvas.refresh(false, None);
}

fn release(app: &Rc<App>, canvas: &Panel) {
    let drag = app.st.borrow_mut().drag.take();
    if canvas.has_capture() {
        canvas.release_mouse();
    }
    if let Some(d) = drag.filter(|d| d.active) {
        let (selection, snap) = {
            let st = app.st.borrow();
            (st.selection.clone(), st.snap)
        };
        let (dx, dy) = (d.now.0 - d.start.0, d.now.1 - d.start.1);
        match d.kind {
            DragKind::Move => {
                app.edit(|doc| doc.move_by(&selection, dx, dy, snap));
            }
            DragKind::Resize(h) => {
                if let Some(id) = selection.first() {
                    let r = app.with_doc(|doc| local_rect(&doc.form, id)).flatten();
                    if let Some(r) = r {
                        app.edit(|doc| doc.set_bounds(id, design::resized(r, h, dx, dy, snap)));
                    }
                }
            }
            DragKind::Window => {}
            DragKind::Marquee => {
                let ids = app.with_doc(|doc| design::marquee(&doc.form, &app.rects(&doc.form), d.start, d.now)).unwrap_or_default();
                if !ids.is_empty() {
                    app.st.borrow_mut().selection = ids;
                }
                app.st.borrow_mut().stale = true;
            }
        }
    }
    canvas.refresh(false, None);
}

fn local_rect(form: &rad_core::model::Form, id: &str) -> Option<Rect> {
    if id == form.root {
        let (w, h) = design::client_size(form);
        Some([0, 0, w, h])
    } else {
        form.node(id)?.placement.as_ref().map(|p| p.bounds_dip)
    }
}

struct Painter<'a> {
    dc: &'a AutoBufferedPaintDC,
    s: f64,
    o: (i32, i32),
    clip: std::cell::Cell<Option<(i32, i32, i32, i32)>>,
}

impl Painter<'_> {
    fn px(&self, v: i32) -> i32 {
        (v as f64 * self.s).round() as i32
    }

    fn rect(&self, r: Rect, fill: Option<Colour>, line: Option<Colour>) {
        match line {
            Some(c) => self.dc.set_pen(c, 1, PenStyle::Solid),
            None => self.dc.set_pen(Colour::rgb(0, 0, 0), 1, PenStyle::Transparent),
        }
        match fill {
            Some(c) => self.dc.set_brush(c, BrushStyle::Solid),
            None => self.dc.set_brush(Colour::rgb(0, 0, 0), BrushStyle::Transparent),
        }
        self.dc.draw_rectangle(self.o.0 + self.px(r[0]), self.o.1 + self.px(r[1]), self.px(r[2]), self.px(r[3]));
    }

    fn text(&self, s: &str, r: Rect, pad: i32, centered: bool, colour: Colour) {
        let (x, y) = (self.o.0 + self.px(r[0]), self.o.1 + self.px(r[1]));
        let (w, h) = (self.px(r[2]), self.px(r[3]));
        let (tw, th) = self.dc.get_text_extent(s);
        self.dc.set_clipping_region(x, y, w.max(1), h.max(1));
        self.dc.set_text_foreground(colour);
        self.dc.draw_text(s, x + if centered { (w - tw) / 2 } else { self.px(pad) }, y + (h - th) / 2);
        self.dc.destroy_clipping_region();
        if let Some(c) = self.clip.get() {
            self.dc.set_clipping_region(c.0, c.1, c.2, c.3);
        }
    }

    fn dot(&self, r: Rect, fill: Colour, edge: Colour) {
        self.dc.set_pen(edge, 1, PenStyle::Solid);
        self.dc.set_brush(fill, BrushStyle::Solid);
        self.dc.draw_circle(self.o.0 + self.px(r[0] + r[2] / 2), self.o.1 + self.px(r[1] + r[3] / 2), self.px(r[2] / 2));
    }

    fn line(&self, a: (i32, i32), b: (i32, i32), c: Colour) {
        self.dc.set_pen(c, 1, PenStyle::Solid);
        self.dc.draw_line(self.o.0 + self.px(a.0), self.o.1 + self.px(a.1), self.o.0 + self.px(b.0), self.o.1 + self.px(b.1));
    }

    fn component(&self, form: &Form, n: &Node, r: Rect, t: &Theme) {
        let def = components::find(&n.kind);
        let custom = |k: &str| components::rgb(n.props.get(k).and_then(|v| v.as_str()).unwrap_or("")).map(|c| Colour::rgb(c.0, c.1, c.2));
        let on = n.props.get("enabled").and_then(|v| v.as_bool()).unwrap_or(true);
        let ink = custom("foreground").unwrap_or(if on { t.ink } else { t.dim });
        let (field, face, edge) = (custom("background").unwrap_or(t.field), custom("background").unwrap_or(t.face), t.edge);
        let text_of = |k: &str| n.props.get(k).and_then(|v| v.as_str()).map(str::to_string).unwrap_or_else(|| def.and_then(|d| d.prop(k)).map_or(String::new(), |p| p.default.to_string()));
        let num = |k: &str, d: i64| n.props.get(k).and_then(|v| v.as_i64()).unwrap_or(d);
        let flag = |k: &str| n.props.get(k).and_then(|v| v.as_bool()).unwrap_or(false);
        let items: Vec<&str> = n.props.get("items").and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|v| v.as_str()).collect()).unwrap_or_default();
        let [x, y, w, h] = r;
        let mark = [x + 2, y + h / 2 - 7, 14, 14];
        if def.is_some_and(|d| !d.visual) {
            self.rect(r, Some(t.face), Some(edge));
            if let Some(b) = crate::icons::icon(&n.kind, 24, t.dark).get_bitmap(Size::new(self.px(24).max(8), self.px(24).max(8))) {
                self.dc.draw_bitmap(&b, self.o.0 + self.px(x + 4), self.o.1 + self.px(y + 4), true);
            }
            return;
        }
        let rows = |skip: i32| {
            for (i, item) in items.iter().enumerate().take(((h - skip) / 18).max(0) as usize) {
                self.text(item, [x, y + skip + i as i32 * 18, w, 18], 6, false, ink);
            }
        };
        match n.kind.as_str() {
            "wx.button" | "wx.togglebutton" => {
                let pressed = flag("checked");
                self.rect(r, Some(if pressed { ACCENT } else { face }), Some(if flag("isDefault") { ACCENT } else { edge }));
                self.text(&text_of("label"), r, 0, true, ink);
            }
            "wx.statictext" => self.text(&text_of("label"), r, 0, false, ink),
            "wx.hyperlink" => self.text(&text_of("label"), r, 0, false, ACCENT),
            "wx.textctrl" | "wx.searchctrl" | "wx.filepicker" | "wx.dirpicker" => {
                let browse = n.kind.ends_with("picker");
                let body = [x, y, if browse { w - 84 } else { w }, h];
                self.rect(body, Some(field), Some(edge));
                let shown = text_of(if browse { "path" } else { "value" });
                self.text(&if flag("password") { "●".repeat(shown.chars().count()) } else { shown }, body, 6, false, ink);
                if browse {
                    self.rect([x + w - 80, y, 80, h], Some(face), Some(edge));
                    self.text("Browse…", [x + w - 80, y, 80, h], 0, true, ink);
                } else if n.kind == "wx.searchctrl" {
                    self.text("🔍", [x + w - 24, y, 22, h], 0, true, t.dim);
                }
            }
            "wx.checkbox" | "wx.radiobutton" => {
                if n.kind == "wx.radiobutton" {
                    self.dot(mark, field, edge);
                    if flag("checked") {
                        self.dot([mark[0] + 3, mark[1] + 3, 8, 8], ACCENT, ACCENT);
                    }
                } else {
                    self.rect(mark, Some(field), Some(edge));
                    if flag("checked") {
                        self.rect([mark[0] + 3, mark[1] + 3, 8, 8], Some(ACCENT), None);
                    }
                }
                self.text(&text_of("label"), r, 22, false, ink);
            }
            "wx.choice" | "wx.combobox" | "wx.spinctrl" | "wx.spindouble" | "wx.datepicker" | "wx.timepicker" => {
                self.rect(r, Some(field), Some(edge));
                let value = match n.kind.as_str() {
                    "wx.spinctrl" | "wx.spindouble" => num("value", 0).to_string(),
                    "wx.choice" => items.get(num("selection", 0) as usize).copied().unwrap_or("").to_string(),
                    "wx.datepicker" => "2026-01-01".into(),
                    "wx.timepicker" => "12:00:00".into(),
                    _ => text_of("value"),
                };
                self.text(&value, r, 6, false, ink);
                self.text(if n.kind.starts_with("wx.spin") || n.kind == "wx.timepicker" { "↕" } else { "▾" }, [x + w - 22, y, 22, h], 0, true, ink);
            }
            "wx.listbox" | "wx.checklistbox" | "wx.treectrl" => {
                self.rect(r, Some(field), Some(edge));
                rows(2);
            }
            "wx.radiobox" | "wx.staticbox" => {
                self.rect([x, y + 8, w, h - 8], custom("background"), Some(edge));
                let label = text_of("label");
                let tw = self.dc.get_text_extent(&label).0;
                self.rect([x + 8, y, (tw as f64 / self.s) as i32 + 8, 16], Some(t.client), None);
                self.text(&label, [x + 12, y, w - 16, 16], 0, false, ink);
                if n.kind == "wx.radiobox" {
                    for (i, item) in items.iter().enumerate() {
                        let top = y + 18 + i as i32 * 20;
                        self.dot([x + 10, top + 3, 12, 12], if i as i64 == num("selection", 0) { ACCENT } else { field }, edge);
                        self.text(item, [x + 28, top, w - 30, 18], 0, false, ink);
                    }
                }
            }
            "wx.listctrl" | "wx.grid" => {
                self.rect(r, Some(field), Some(edge));
                let grid = n.kind == "wx.grid";
                let cols = if grid { num("cols", 3) as i32 } else { items.len() as i32 };
                let colw = if grid { 80 } else { 120 };
                let left = if grid { 40 } else { 0 };
                self.rect([x, y, w, 22], Some(face), Some(edge));
                for i in 0..cols.min((w - left) / colw + 1) {
                    let cx = x + left + i * colw;
                    let title = if grid { char::from(b'A' + (i % 26) as u8).to_string() } else { items.get(i as usize).copied().unwrap_or("").to_string() };
                    self.text(&title, [cx, y, colw.min(x + w - cx), 22], 6, grid, ink);
                    if cx + colw < x + w {
                        self.line((cx + colw, y), (cx + colw, y + if grid { h } else { 22 }), edge);
                    }
                }
                if grid {
                    for i in 0..(num("rows", 5) as i32).min((h - 22) / 20) {
                        let top = y + 22 + i * 20;
                        self.text(&(i + 1).to_string(), [x, top, left, 20], 0, true, t.dim);
                        self.line((x, top + 20), (x + w, top + 20), edge);
                    }
                }
            }
            "wx.gauge" => {
                self.rect(r, Some(face), Some(edge));
                let fill = (w as i64 * num("value", 40).min(num("range", 100)) / num("range", 100).max(1)) as i32;
                self.rect([x, y, fill, h], Some(Colour::rgb(46, 180, 80)), None);
            }
            "wx.slider" => {
                self.rect([x, y + h / 2 - 2, w, 4], Some(face), Some(edge));
                let (lo, hi) = (num("min", 0), num("max", 100));
                let at = x + ((w - 8) as i64 * (num("value", 0).clamp(lo, hi.max(lo)) - lo) / (hi - lo).max(1)) as i32;
                self.rect([at, y + h / 2 - 10, 8, 20], Some(ACCENT), None);
            }
            "wx.staticline" => self.line((x, y + h / 2), (x + w, y + h / 2), edge),
            "wx.bitmapbutton" | "wx.colourpicker" | "wx.fontpicker" => {
                self.rect(r, Some(face), Some(edge));
                match n.kind.as_str() {
                    "wx.colourpicker" => self.rect([x + 8, y + 6, w - 16, h - 12], Some(Colour::rgb(0, 0, 0)), Some(edge)),
                    "wx.fontpicker" => self.text("Segoe UI, 9", r, 0, true, ink),
                    _ => self.text(&text_of("art"), r, 0, true, ink),
                }
            }
            "wx.calendar" => {
                self.rect(r, Some(field), Some(edge));
                self.text("◀   January 2026   ▶", [x, y, w, 24], 0, true, ink);
                for i in 0..35 {
                    self.text(&(i % 31 + 1).to_string(), [x + (i % 7) * w / 7, y + 28 + (i / 7) * (h - 28) / 5, w / 7, (h - 28) / 5], 0, true, ink);
                }
            }
            "wx.notebook" => {
                self.rect(r, Some(face), Some(edge));
                let shown = num("selection", 0);
                for (i, page) in n.children.iter().filter_map(|c| form.node(c)).enumerate() {
                    let tab = [x + 2 + i as i32 * TAB_WIDTH, y + 2, TAB_WIDTH - 2, design::TAB_BAR - 2];
                    self.rect(tab, Some(if i as i64 == shown { t.client } else { face }), Some(edge));
                    self.text(page.props.get("title").and_then(|v| v.as_str()).unwrap_or(&page.name), tab, 0, true, ink);
                }
            }
            "wx.splitter" => self.rect(r, Some(face), Some(edge)),
            "wx.panel" | "wx.scrolled" | "wx.page" => self.rect(r, Some(custom("background").unwrap_or(t.client)), Some(edge)),
            _ => {
                self.rect(r, Some(Colour::rgb(255, 220, 220)), Some(Colour::rgb(200, 40, 40)));
                self.text(&format!("missing: {}", n.kind), r, 4, false, Colour::rgb(20, 20, 20));
            }
        }
    }
}

struct Theme {
    dark: bool,
    workspace: Colour,
    title: Colour,
    client: Colour,
    face: Colour,
    field: Colour,
    edge: Colour,
    ink: Colour,
    dim: Colour,
}

fn theme(dark: bool) -> Theme {
    let c = |d: (u8, u8, u8), l: (u8, u8, u8)| {
        let v = if dark { d } else { l };
        Colour::rgb(v.0, v.1, v.2)
    };
    Theme {
        dark,
        workspace: c((24, 25, 28), (214, 218, 224)),
        title: c((45, 46, 51), (250, 250, 250)),
        client: c((36, 37, 41), (240, 240, 240)),
        face: c((54, 56, 62), (225, 225, 225)),
        field: c((28, 29, 33), (255, 255, 255)),
        edge: c((98, 102, 112), (140, 140, 140)),
        ink: c((228, 230, 235), (20, 20, 20)),
        dim: c((128, 132, 142), (140, 140, 140)),
    }
}

fn paint(app: &App, canvas: &Panel) {
    let dc = AutoBufferedPaintDC::new(canvas);
    let t = theme(app.dark);
    dc.set_background(t.workspace);
    dc.clear();
    let st = app.st.borrow();
    let Some(doc) = st.active_form().and_then(|n| st.docs.get(&n)) else { return };
    if let Some(mut font) = canvas.get_font() {
        font.set_point_size(((font.get_point_size() as f64 * st.zoom).round() as i32).max(5));
        dc.set_font(&font);
    }
    let s = scale(canvas, st.zoom);
    let o = (canvas.from_dip_int(20) + st.scroll.0, canvas.from_dip_int(20) + st.scroll.1);
    let form = &doc.form;
    let mut rects = app.rects(form);
    let preview = app.preview.borrow();
    let shot = preview.shot.as_ref().filter(|x| x.form == form.name);
    let cut = shot.map_or((0, TITLE), |x| x.offset());
    let mut ghosts = vec![];
    if let Some(d) = st.drag.filter(|d| d.active) {
        let (dx, dy) = (d.now.0 - d.start.0, d.now.1 - d.start.1);
        match d.kind {
            DragKind::Move => {
                let moving: Vec<String> = doc.top_level(&st.selection).iter().flat_map(|i| form.subtree(i)).collect();
                for (id, r) in &mut rects {
                    if moving.contains(id) {
                        let from = *r;
                        r[0] = design::snap(r[0] + dx, st.snap);
                        r[1] = design::snap(r[1] + dy, st.snap);
                        ghosts.push((from, *r));
                    }
                }
            }
            DragKind::Resize(h) => {
                if let Some((_, r)) = rects.iter_mut().find(|(i, _)| Some(i) == st.selection.first()) {
                    *r = design::resized(*r, h, dx, dy, st.snap);
                }
            }
            DragKind::Marquee | DragKind::Window => {}
        }
    }
    let Some(&(_, [_, _, w, h])) = rects.first() else { return };
    let p = Painter { dc: &dc, s, o: (o.0 + (cut.0 as f64 * s).round() as i32, o.1 + (cut.1 as f64 * s).round() as i32), clip: Default::default() };
    match shot {
        Some(shot) => {
            dc.draw_bitmap(&shot.bitmap, o.0, o.1, false);
            for (from, to) in ghosts {
                if let Some(b) = shot.crop(from) {
                    dc.draw_bitmap(&b, p.o.0 + p.px(to[0]), p.o.1 + p.px(to[1]), false);
                }
            }
            for (id, r) in &rects {
                if let Some(n) = form.node(id).filter(|n| !design::visual(n)) {
                    p.component(form, n, *r, &t);
                }
            }
        }
        None if cfg!(windows) => {
            dc.set_text_foreground(t.dim);
            dc.draw_text("Loading form…", o.0, o.1);
        }
        None => {
            let title = form.node(&form.root).and_then(|n| n.props.get("title")).and_then(|v| v.as_str()).unwrap_or("");
            let bar = Painter { dc: &dc, s, o, clip: Default::default() };
            bar.rect([0, 0, w, TITLE], Some(t.title), Some(t.edge));
            bar.text(title, [0, 0, w, TITLE], 10, false, t.ink);
            p.rect([0, 0, w, h], Some(t.client), Some(t.edge));
            let mut stack = vec![form.root.as_str()];
            while let Some(id) = stack.pop() {
                let Some(n) = form.node(id) else { continue };
                if id != form.root
                    && let Some((_, r)) = rects.iter().find(|(i, _)| i == id)
                {
                    p.component(form, n, *r, &t);
                }
                stack.extend(n.children.iter().rev().map(String::as_str));
            }
        }
    }
    for (id, r) in &rects {
        if st.selection.contains(id) {
            p.rect(*r, None, Some(ACCENT));
            p.rect([r[0] - 1, r[1] - 1, r[2] + 2, r[3] + 2], None, Some(ACCENT));
            if st.selection.len() == 1 {
                for ((hx, hy), (x, y)) in design::handles(*r) {
                    if !(*id == form.root && (hx < 0 || hy < 0)) {
                        p.rect([x - design::HANDLE, y - design::HANDLE, design::HANDLE * 2, design::HANDLE * 2], Some(Colour::rgb(255, 255, 255)), Some(ACCENT));
                    }
                }
            }
        }
    }
    if let Some(d) = st.drag.filter(|d| d.active && d.kind == DragKind::Marquee) {
        p.rect([d.start.0.min(d.now.0), d.start.1.min(d.now.1), (d.now.0 - d.start.0).abs(), (d.now.1 - d.start.1).abs()], None, Some(ACCENT));
    }
}

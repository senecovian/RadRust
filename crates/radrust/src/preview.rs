use crate::App;
use rad_core::{components, design::{self, Rect}, model::{Form, Node}};
use serde_json::Value;
use wxdragon::ffi::wxd_Window_t;
use wxdragon::prelude::*;

#[allow(dead_code, unused_imports)]
mod runtime {
    include!("../../rad-core/src/runtime.rs.txt");

    pub fn reset_commands() {
        COMMANDS.with(|c| c.borrow_mut().clear());
    }
}

#[derive(Clone, Copy)]
enum Host {
    Plain,
    Book(Notebook),
    Split(SplitterWindow),
}

#[derive(Clone, Copy)]
struct W(*mut wxd_Window_t);

impl WxWidget for W {
    fn handle_ptr(&self) -> *mut wxd_Window_t {
        self.0
    }
}

fn w(widget: &impl WxWidget) -> W {
    W(widget.handle_ptr())
}

pub struct Shot {
    pub form: String,
    pub rgba: Vec<u8>,
    pub width: i32,
    pub bitmap: Bitmap,
    pub zoom: f64,
    pub dpi: f64,
    pub content: (i32, i32),
    pub rects: Vec<(String, Rect)>,
    pub tabs: Vec<(String, usize, Rect)>,
}

impl Shot {
    pub fn offset(&self) -> (i32, i32) {
        ((self.content.0 as f64 / self.dpi).round() as i32, (self.content.1 as f64 / self.dpi).round() as i32)
    }

    pub fn crop(&self, r: Rect) -> Option<Bitmap> {
        let k = self.dpi;
        let height = (self.rgba.len() / 4) as i32 / self.width.max(1);
        let (x, y) = ((self.content.0 + (r[0] as f64 * k).round() as i32).max(0), (self.content.1 + (r[1] as f64 * k).round() as i32).max(0));
        let (cw, ch) = (((r[2] as f64 * k).round() as i32).min(self.width - x), ((r[3] as f64 * k).round() as i32).min(height - y));
        if cw <= 0 || ch <= 0 {
            return None;
        }
        let data: Vec<u8> = (y..y + ch).flat_map(|row| self.rgba[((row * self.width + x) * 4) as usize..((row * self.width + x + cw) * 4) as usize].iter().copied()).collect();
        Bitmap::from_rgba(&scale(&data, cw, ch, self.zoom).0, ((cw as f64 * self.zoom).round() as u32).max(1), ((ch as f64 * self.zoom).round() as u32).max(1))
    }
}

fn scale(src: &[u8], w: i32, h: i32, zoom: f64) -> (Vec<u8>, i32, i32) {
    let (nw, nh) = (((w as f64 * zoom).round() as i32).max(1), ((h as f64 * zoom).round() as i32).max(1));
    if (nw, nh) == (w, h) {
        return (src.to_vec(), w, h);
    }
    let mut out = Vec::with_capacity((nw * nh * 4) as usize);
    let at = |v: i32, n: i32, m: i32| ((v as f64 + 0.5) * n as f64 / m as f64 - 0.5).clamp(0.0, (n - 1) as f64);
    for y in 0..nh {
        let fy = at(y, h, nh);
        let (y0, ty) = (fy as i32, fy.fract());
        for x in 0..nw {
            let fx = at(x, w, nw);
            let (x0, tx) = (fx as i32, fx.fract());
            let px = |x: i32, y: i32, c: usize| src[((y.min(h - 1) * w + x.min(w - 1)) * 4) as usize + c] as f64;
            for c in 0..4 {
                let top = px(x0, y0, c) * (1.0 - tx) + px(x0 + 1, y0, c) * tx;
                let low = px(x0, y0 + 1, c) * (1.0 - tx) + px(x0 + 1, y0 + 1, c) * tx;
                out.push((top * (1.0 - ty) + low * ty).round() as u8);
            }
        }
    }
    (out, nw, nh)
}

struct Built {
    frame: Frame,
    content: W,
    nodes: Vec<(String, W)>,
}

fn text(n: &Node, key: &str) -> String {
    let default = components::find(&n.kind).and_then(|d| d.prop(key)).map_or("", |p| p.default);
    n.props.get(key).and_then(Value::as_str).unwrap_or(default).into()
}

fn int(n: &Node, key: &str) -> i32 {
    let default = components::find(&n.kind).and_then(|d| d.prop(key)).and_then(|p| p.default.parse().ok()).unwrap_or(0);
    n.props.get(key).and_then(Value::as_i64).map_or(default, |v| v as i32)
}

fn flag(n: &Node, key: &str) -> bool {
    let default = components::find(&n.kind).and_then(|d| d.prop(key)).is_some_and(|p| p.default == "true");
    n.props.get(key).and_then(Value::as_bool).unwrap_or(default)
}

fn items(n: &Node) -> Vec<String> {
    n.props.get("items").and_then(Value::as_array).map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

fn create(n: &Node, p: &W, host: &mut Host) -> W {
    let (label, value, list) = (text(n, "label"), text(n, "value"), items(n));
    let names: Vec<&str> = list.iter().map(String::as_str).collect();
    macro_rules! make {
        ($b:expr) => {{
            let c = $b.build();
            w(&c)
        }};
        ($b:expr, $c:ident => $then:expr) => {{
            let $c = $b.build();
            $then;
            w(&$c)
        }};
    }
    match n.kind.as_str() {
        "wx.statictext" => make!(StaticText::builder(p).with_label(&label)),
        "wx.button" => make!(Button::builder(p).with_label(&label), c => if flag(n, "isDefault") { c.set_default() }),
        "wx.textctrl" => {
            let styles = [("multiline", TextCtrlStyle::MultiLine), ("password", TextCtrlStyle::Password), ("readOnly", TextCtrlStyle::ReadOnly)];
            let style = styles.into_iter().filter(|s| flag(n, s.0)).map(|s| s.1).reduce(|a, b| a | b);
            let builder = TextCtrl::builder(p);
            let builder = match style {
                Some(s) => builder.with_style(s),
                None => builder,
            };
            make!(builder, c => c.change_value(&value))
        }
        "wx.checkbox" => make!(CheckBox::builder(p).with_label(&label), c => c.set_value(flag(n, "checked"))),
        "wx.radiobutton" => make!(RadioButton::builder(p).with_label(&label), c => c.set_value(flag(n, "checked"))),
        "wx.togglebutton" => make!(ToggleButton::builder(p).with_label(&label), c => c.set_value(flag(n, "checked"))),
        "wx.listbox" => make!(ListBox::builder(p), c => names.iter().for_each(|i| c.append(i))),
        "wx.combobox" => make!(ComboBox::builder(p), c => { names.iter().for_each(|i| c.append(i)); c.set_value(&value) }),
        "wx.choice" => make!(Choice::builder(p), c => { names.iter().for_each(|i| c.append(i)); c.set_selection(int(n, "selection") as u32) }),
        "wx.radiobox" => make!(RadioBox::builder(p, &names).with_label(&label).with_major_dimension(1), c => c.set_selection(int(n, "selection"))),
        "wx.checklistbox" => make!(CheckListBox::builder(p), c => names.iter().for_each(|i| c.append(i))),
        "wx.bitmapbutton" => make!(BitmapButton::builder(p).with_bitmap(Some(runtime::art(&text(n, "art"))))),
        "wx.staticline" => make!(StaticLine::builder(p)),
        "wx.hyperlink" => make!(HyperlinkCtrl::builder(p).with_label(&label).with_url(&text(n, "url"))),
        "wx.searchctrl" => make!(SearchCtrl::builder(p).with_value(&value)),
        "wx.spinctrl" => make!(SpinCtrl::builder(p).with_range(int(n, "min"), int(n, "max")).with_initial_value(int(n, "value"))),
        "wx.spindouble" => make!(SpinCtrlDouble::builder(p).with_range(int(n, "min") as f64, int(n, "max") as f64).with_initial_value(int(n, "value") as f64)),
        "wx.slider" => make!(Slider::builder(p).with_min_value(int(n, "min")).with_max_value(int(n, "max")).with_value(int(n, "value"))),
        "wx.gauge" => make!(Gauge::builder(p).with_range(int(n, "range")), c => c.set_value(int(n, "value"))),
        "wx.treectrl" => make!(TreeCtrl::builder(p), c => runtime::fill_tree(&c, &names)),
        "wx.listctrl" => make!(ListCtrl::builder(p).with_style(ListCtrlStyle::Report), c => runtime::add_columns(&c, &names)),
        "wx.grid" => make!(Grid::builder(p), c => c.create_grid(int(n, "rows"), int(n, "cols"), GridSelectionMode::Cells)),
        "wx.calendar" => make!(CalendarCtrl::builder(p)),
        "wx.datepicker" => make!(DatePickerCtrl::builder(p)),
        "wx.timepicker" => make!(TimePickerCtrl::builder(p)),
        "wx.colourpicker" => make!(ColourPickerCtrl::builder(p)),
        "wx.filepicker" => make!(FilePickerCtrl::builder(p).with_path(&text(n, "path"))),
        "wx.dirpicker" => make!(DirPickerCtrl::builder(p).with_path(&text(n, "path"))),
        "wx.fontpicker" => make!(FontPickerCtrl::builder(p)),
        "wx.panel" => make!(Panel::builder(p)),
        "wx.scrolled" => make!(ScrolledWindow::builder(p)),
        "wx.staticbox" => make!(StaticBox::builder(p).with_label(&label)),
        "wx.notebook" => make!(Notebook::builder(p), c => *host = Host::Book(c)),
        "wx.page" => make!(Panel::builder(p)),
        "wx.splitter" => make!(SplitterWindow::builder(p), c => *host = Host::Split(c)),
        _ => make!(StaticText::builder(p).with_label(&format!("missing: {}", n.kind))),
    }
}

fn style(n: &Node, c: &W) {
    if !flag(n, "enabled") {
        c.enable(false);
    }
    for (key, back) in [("foreground", false), ("background", true)] {
        if let Some((r, g, b)) = components::rgb(&text(n, key)) {
            if back { c.set_background_color(Colour::rgb(r, g, b)) } else { c.set_foreground_color(Colour::rgb(r, g, b)) }
        }
    }
    let (size, bold) = (int(n, "fontSize"), flag(n, "bold"));
    if (size > 0 || bold)
        && let Some(mut font) = c.get_font()
    {
        if size > 0 {
            font.set_point_size(size);
        }
        if bold {
            font.make_bold();
        }
        c.set_font(&font);
    }
}

fn build(owner: &Frame, form: &Form) -> Option<Built> {
    let root = form.node(&form.root)?;
    let builder = Frame::builder().with_parent(owner).with_title(&text(root, "title"));
    let fixed = FrameStyle::Caption | FrameStyle::SystemMenu | FrameStyle::CloseBox | FrameStyle::MinimizeBox;
    let base = if flag(root, "resizable") { FrameStyle::Default } else { fixed };
    let frame = builder.with_style(base | FrameStyle::NoTaskbar | FrameStyle::FloatOnParent).build();
    let content = Panel::builder(&frame).build();
    let (cw, ch) = design::client_size(form);
    let mut nodes = vec![(root.id.clone(), w(&content))];
    let mut hosts = std::collections::HashMap::new();
    let mut i = 0;
    while i < nodes.len() {
        let (id, host) = (nodes[i].0.clone(), nodes[i].1);
        i += 1;
        let Some(n) = form.node(&id) else { continue };
        let kids: Vec<&Node> = n.children.iter().filter_map(|c| form.node(c)).collect();
        let mut made = vec![];
        for k in &kids {
            if design::visual(k) {
                let mut special = Host::Plain;
                let c = create(k, &host, &mut special);
                hosts.insert(k.id.clone(), special);
                style(k, &c);
                made.push((*k, c));
                nodes.push((k.id.clone(), c));
            } else {
                let list = items(k);
                let names: Vec<&str> = list.iter().map(String::as_str).collect();
                match k.kind.as_str() {
                    "wx.menubar" => {
                        runtime::menu_bar(&frame, &names);
                    }
                    "wx.toolbar" => {
                        runtime::tool_bar(&frame, &names);
                    }
                    "wx.statusbar" => {
                        let bar = frame.create_status_bar(int(k, "fields"), 0, -1, &k.name);
                        bar.set_status_text(&text(k, "text"), 0);
                    }
                    _ => {}
                }
            }
        }
        let kind = design::layout_kind(n);
        let flags = |expand: bool| if expand { SizerFlag::All | SizerFlag::Expand } else { SizerFlag::All };
        let special = hosts.get(&id).copied().unwrap_or(Host::Plain);
        if let Host::Book(book) = special {
            for (k, c) in &made {
                book.add_page(c, &text(k, "title"), false, None);
            }
            book.set_selection(int(n, "selection").clamp(0, made.len().saturating_sub(1) as i32) as usize);
        } else if let Host::Split(split) = special {
            let sash = host.from_dip_int(int(n, "sash"));
            match made[..] {
                [(_, a), (_, b), ..] => {
                    if flag(n, "vertical") { split.split_horizontally(&a, &b, sash) } else { split.split_vertically(&a, &b, sash) };
                }
                [(_, a)] => split.initialize(&a),
                _ => {}
            }
        } else if kind == "grid" {
            let sizer = FlexGridSizer::builder(0, int(n, "columns").max(1)).build();
            for (k, c) in &made {
                let p = k.placement.clone().unwrap_or_default();
                sizer.add(c, p.proportion, flags(p.expand), host.from_dip_int(p.border));
            }
            host.set_sizer(sizer, true);
        } else if kind == "absolute" {
            for (k, c) in &made {
                let [x, y, wd, ht] = k.placement.clone().unwrap_or_default().bounds_dip.map(|v| host.from_dip_int(v));
                c.set_size_with_pos(x, y, wd, ht);
            }
        } else {
            let sizer = BoxSizer::builder(if kind == "vbox" { Orientation::Vertical } else { Orientation::Horizontal }).build();
            for (k, c) in &made {
                let p = k.placement.clone().unwrap_or_default();
                sizer.add(c, p.proportion, flags(p.expand), host.from_dip_int(p.border));
            }
            host.set_sizer(sizer, true);
        }
    }
    runtime::fill(&frame, &content);
    frame.set_client_size(frame.from_dip(Size::new(cw, ch)));
    frame.layout();
    Some(Built { content: w(&content), frame, nodes })
}

#[derive(Default)]
pub struct Preview {
    key: String,
    built: Option<(String, Frame, W, Vec<(String, W)>)>,
    wait: u8,
    pub shot: Option<Shot>,
}

impl App {
    #[cfg(windows)]
    pub fn update_preview(&self) {
        use crate::win32;
        let state = {
            let st = self.st.borrow();
            let Some(tab) = st.tabs.get(st.current).filter(|t| t.design) else { return };
            tab.form.as_ref().and_then(|name| st.docs.get(name).map(|d| (format!("{name}\n{}\n{}", st.zoom, d.form.to_json()), name.clone(), d.form.clone(), st.zoom)))
        };
        let Some((key, name, form, zoom)) = state else { return };
        let mut preview = self.preview.borrow_mut();
        if preview.key != key {
            if let Some((_, frame, ..)) = preview.built.take() {
                frame.destroy();
            }
            runtime::reset_commands();
            preview.key = key;
            if let Some(b) = build(&self.v.frame, &form) {
                let frame = b.frame;
                win32::show_offscreen(frame.get_handle(), self.v.frame.get_handle(), || {
                    frame.show(true);
                });
                preview.built = Some((name, b.frame, b.content, b.nodes));
                preview.wait = 8;
            }
            return;
        }
        if preview.wait == 0 {
            return;
        }
        preview.wait -= 1;
        if preview.wait > 0 {
            return;
        }
        let Some((name, frame, content, nodes)) = &preview.built else { return };
        let Some((rgba, width, height, seen)) = win32::capture(frame.get_handle()) else { return };
        let origin = win32::rect(content.get_handle());
        let dpi = frame.from_dip_int(1000) as f64 / 1000.0;
        let dip = |v: i32| (v as f64 / dpi).round() as i32;
        let local = |r: win32::Rect| [dip(r.l - origin.l), dip(r.t - origin.t), dip(r.r - r.l), dip(r.b - r.t)];
        let (cw, ch) = design::client_size(&form);
        let mut rects = vec![(form.root.clone(), [0, 0, cw, ch])];
        let mut tabs = vec![];
        let mut hidden: Vec<String> = vec![];
        for (id, c) in nodes.iter().skip(1) {
            let Some(n) = form.node(id) else { continue };
            let parent = form.parent_of(id);
            let shown = parent.is_none_or(|p| p.kind != "wx.notebook" || p.children.iter().position(|c| c == id) == Some(int(p, "selection").clamp(0, p.children.len().saturating_sub(1) as i32) as usize));
            if !shown || parent.is_some_and(|p| hidden.contains(&p.id)) {
                hidden.push(id.clone());
                continue;
            }
            rects.push((id.clone(), local(win32::rect(c.get_handle()))));
            if n.kind == "wx.notebook" {
                let at = win32::rect(c.get_handle());
                for i in 0..n.children.len() {
                    if let Some(t) = win32::tab_rect(c.get_handle(), i) {
                        tabs.push((id.clone(), i, local(win32::Rect { l: at.l + t.l, t: at.t + t.t, r: at.l + t.r, b: at.t + t.b })));
                    }
                }
            }
        }
        rects.extend(design::bounds(&form).into_iter().filter(|b| form.node(&b.0).is_some_and(|n| !design::visual(n))));
        let (scaled, sw, sh) = scale(&rgba, width, height, zoom);
        if let Some(bitmap) = Bitmap::from_rgba(&scaled, sw as u32, sh as u32) {
            preview.shot = Some(Shot { form: name.clone(), rgba, width, bitmap, zoom, dpi, content: (origin.l - seen.l, origin.t - seen.t), rects, tabs });
        }
        drop(preview);
        self.refresh_canvas();
    }

    #[cfg(not(windows))]
    pub fn update_preview(&self) {}

    pub fn rects(&self, form: &Form) -> Vec<(String, Rect)> {
        match &self.preview.borrow().shot {
            Some(s) if s.form == form.name && s.rects.len() == design::bounds(form).len() => s.rects.clone(),
            _ => design::bounds(form),
        }
    }
}

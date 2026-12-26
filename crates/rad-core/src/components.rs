use crate::Result;
use serde_json::Value;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ty {
    Text,
    Bool,
    Int(i32, i32),
    List,
    Size,
    Color,
}

impl Ty {
    pub fn check(self, v: &Value) -> Result<()> {
        let ok = match self {
            Ty::Text => v.as_str().is_some_and(|s| !s.contains('\0')),
            Ty::Color => v.as_str().is_some_and(|s| s.is_empty() || rgb(s).is_some()),
            Ty::Bool => v.is_boolean(),
            Ty::Int(a, b) => v.as_i64().is_some_and(|n| n >= a as i64 && n <= b as i64),
            Ty::List => v.as_array().is_some_and(|a| a.iter().all(|s| s.as_str().is_some_and(|s| !s.contains('\0')))),
            Ty::Size => v.as_array().is_some_and(|a| a.len() == 2 && a.iter().all(|n| n.as_i64().is_some_and(|n| (16..=8192).contains(&n)))),
        };
        ok.then_some(()).ok_or_else(|| match self {
            Ty::Int(a, b) => format!("expected a whole number from {a} to {b}"),
            Ty::Size => "expected width, height from 16 to 8192".into(),
            Ty::Color => "expected #RRGGBB or empty".into(),
            _ => format!("expected {self:?}"),
        })
    }

    pub fn parse(self, s: &str) -> Result<Value> {
        let v = match self {
            Ty::Text | Ty::Color => Value::from(s),
            Ty::Bool => Value::from(matches!(s, "true" | "True" | "1")),
            Ty::Int(..) => Value::from(s.trim().parse::<i64>().map_err(|_| "expected a whole number")?),
            Ty::List => Value::from(s.split('|').filter(|x| !x.is_empty()).collect::<Vec<_>>()),
            Ty::Size => Value::from(s.split([',', 'x']).map(|x| x.trim().parse::<i64>().unwrap_or(-1)).collect::<Vec<_>>()),
        };
        self.check(&v)?;
        Ok(v)
    }
}

pub fn rgb(s: &str) -> Option<(u8, u8, u8)> {
    let h = s.strip_prefix('#').filter(|h| h.len() == 6 && h.is_ascii())?;
    let at = |i| u8::from_str_radix(&h[i..i + 2], 16).ok();
    Some((at(0)?, at(2)?, at(4)?))
}

#[derive(Clone, Copy)]
pub struct Prop {
    pub name: &'static str,
    pub ty: Ty,
    pub default: &'static str,
    pub help: &'static str,
}

pub struct Event {
    pub name: &'static str,
    pub signature: &'static str,
    pub bind: &'static str,
    pub payload: &'static str,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Group {
    Frame,
    Standard,
    Additional,
    Common,
    Containers,
    Pickers,
    System,
}

pub const GROUPS: &[(Group, &str)] = &[(Group::Standard, "Standard"), (Group::Additional, "Additional"), (Group::Common, "Common Controls"), (Group::Containers, "Containers"), (Group::Pickers, "Pickers"), (Group::System, "System && Dialogs")];

pub struct Component {
    pub kind: &'static str,
    pub label: &'static str,
    pub group: Group,
    pub rust: &'static str,
    pub stem: &'static str,
    pub aliases: &'static str,
    pub size: (i32, i32),
    pub container: bool,
    pub visual: bool,
    pub ctor: &'static str,
    pub props: &'static [Prop],
    pub events: &'static [Event],
}

impl Component {
    pub fn prop(&self, name: &str) -> Option<&'static Prop> {
        let own = self.props.iter().find(|p| p.name == name);
        own.or_else(|| self.common().iter().find(|p| p.name == name))
    }

    pub fn common(&self) -> &'static [Prop] {
        if self.visual && self.group != Group::Frame { COMMON } else { &[] }
    }

    pub fn all_props(&self) -> impl Iterator<Item = &'static Prop> {
        self.props.iter().chain(self.common())
    }

    pub fn event(&self, name: &str) -> Option<&'static Event> {
        self.events.iter().find(|e| e.name == name)
    }

    pub fn signature(&self, event: &str) -> Option<&'static str> {
        self.event(event).map(|e| e.signature)
    }

    pub fn matches(&self, q: &str) -> bool {
        let q = q.to_lowercase();
        self.label.to_lowercase().contains(&q) || self.aliases.contains(&q)
    }
}

const fn p(name: &'static str, ty: Ty, default: &'static str, help: &'static str) -> Prop {
    Prop { name, ty, default, help }
}

const fn e(name: &'static str, signature: &'static str, bind: &'static str, payload: &'static str) -> Event {
    Event { name, signature, bind, payload }
}

pub const COMMON: &[Prop] = &[
    p("enabled", Ty::Bool, "true", "Whether the user can interact"),
    p("visible", Ty::Bool, "true", "Whether the control is shown at startup"),
    p("tooltip", Ty::Text, "", "Hover help text"),
    p("foreground", Ty::Color, "", "Text colour as #RRGGBB, empty for the system colour"),
    p("background", Ty::Color, "", "Background colour as #RRGGBB, empty for the system colour"),
    p("fontSize", Ty::Int(0, 96), "0", "Font point size, 0 for the system size"),
    p("bold", Ty::Bool, "false", "Bold text"),
];

const COLUMNS: Prop = p("columns", Ty::Int(1, 50), "2", "Column count when layout is grid");
const LABEL: Prop = p("label", Ty::Text, "", "Caption shown on the control");
const ITEMS: Prop = p("items", Ty::List, "", "Entries separated by |");
const VALUE: Prop = p("value", Ty::Text, "", "Initial text");
const PATH: Prop = p("path", Ty::Text, "", "Initial path");
const CHECKED: Prop = p("checked", Ty::Bool, "false", "Initially checked");
const VERTICAL: Prop = p("vertical", Ty::Bool, "false", "Lay out vertically");
const TITLE: Prop = p("title", Ty::Text, "", "Title text");
const FILTER: Prop = p("filter", Ty::Text, "All files (*.*)|*.*", "wxWidgets wildcard, description|pattern");
const RANGE: Ty = Ty::Int(-1_000_000, 1_000_000);
const MIN: Prop = p("min", RANGE, "0", "Minimum");
const MAX: Prop = p("max", RANGE, "100", "Maximum");
const NUMBER: Prop = p("value", RANGE, "0", "Current value");
const SELECT: &[Event] = &[e("select", "select.v1", "on_selection_changed", "SelectEvent::new(ui.{n}.get_selection(), ui.{n}.get_string_selection())")];
const CLICK: &[Event] = &[e("click", "command.v1", "on_click", "ClickEvent")];

macro_rules! c {
    ($kind:literal, $label:literal, $group:ident, $rust:literal, $stem:literal, $alias:literal, $size:expr, $flags:literal, $ctor:literal, $props:expr, $events:expr) => {
        Component { kind: $kind, label: $label, group: Group::$group, rust: $rust, stem: $stem, aliases: $alias, size: $size, container: $flags & 1 != 0, visual: $flags & 2 == 0, ctor: $ctor, props: $props, events: $events }
    };
}

pub static COMPONENTS: &[Component] = &[
    c!("wx.frame", "Frame", Frame, "Frame", "window", "window form", (624, 441), 1, "", &[p("title", Ty::Text, "Form", "Window title"), p("clientSizeDip", Ty::Size, "624, 441", "Client area width, height"), p("resizable", Ty::Bool, "true", "Allow the user to resize the window"), p("centered", Ty::Bool, "true", "Centre on screen at startup"), COLUMNS], &[e("close", "command.v1", "on_close", "ClickEvent")]),
    c!("wx.statictext", "StaticText", Standard, "StaticText", "text", "label caption text", (120, 24), 0, "StaticText::builder(&{p}).with_label({label}).build()", &[LABEL], &[]),
    c!("wx.button", "Button", Standard, "Button", "button", "push command ok", (104, 32), 0, "Button::builder(&{p}).with_label({label}).build()", &[LABEL, p("isDefault", Ty::Bool, "false", "Activated by Enter")], CLICK),
    c!("wx.textctrl", "TextCtrl", Standard, "TextCtrl", "input", "edit entry input textbox memo", (200, 28), 0, "TextCtrl::builder(&{p}){style}.build();\n{n}.change_value({value})", &[VALUE, p("multiline", Ty::Bool, "false", "Accept several lines"), p("password", Ty::Bool, "false", "Mask characters"), p("readOnly", Ty::Bool, "false", "Prevent editing")], &[e("textChanged", "text.v1", "on_text_updated", "TextChangedEvent { value: ui.{n}.get_value() }")]),
    c!("wx.checkbox", "CheckBox", Standard, "CheckBox", "check", "boolean tick option", (120, 24), 0, "CheckBox::builder(&{p}).with_label({label}).build();\n{n}.set_value({checked})", &[LABEL, CHECKED], &[e("toggle", "toggle.v1", "on_toggled", "ToggleEvent { checked: ui.{n}.get_value() }")]),
    c!("wx.radiobutton", "RadioButton", Standard, "RadioButton", "radio", "option exclusive", (120, 24), 0, "RadioButton::builder(&{p}).with_label({label}).build();\n{n}.set_value({checked})", &[LABEL, CHECKED], &[e("select", "command.v1", "on_selected", "ClickEvent")]),
    c!("wx.togglebutton", "ToggleButton", Standard, "ToggleButton", "toggle", "toggle switch", (104, 32), 0, "ToggleButton::builder(&{p}).with_label({label}).build();\n{n}.set_value({checked})", &[LABEL, CHECKED], &[e("toggle", "toggle.v1", "on_toggle", "ToggleEvent { checked: ui.{n}.get_value() }")]),
    c!("wx.listbox", "ListBox", Standard, "ListBox", "list", "items rows", (160, 112), 0, "ListBox::builder(&{p}).build();\n{n}.append({item})", &[ITEMS], SELECT),
    c!("wx.combobox", "ComboBox", Standard, "ComboBox", "combo", "dropdown edit select", (160, 28), 0, "ComboBox::builder(&{p}).build();\n{n}.append({item});\n{n}.set_value({value})", &[ITEMS, VALUE], SELECT),
    c!("wx.choice", "Choice", Standard, "Choice", "choice", "dropdown select", (160, 28), 0, "Choice::builder(&{p}).build();\n{n}.append({item});\n{n}.set_selection({selection})", &[ITEMS, p("selection", Ty::Int(0, 10_000), "0", "Selected index")], SELECT),
    c!("wx.radiobox", "RadioBox", Standard, "RadioBox", "radio_group", "radio group options", (180, 96), 0, "RadioBox::builder(&{p}, &[{items}]).with_label({label}).with_major_dimension(1).build();\n{n}.set_selection({selection})", &[LABEL, ITEMS, p("selection", Ty::Int(0, 10_000), "0", "Selected index")], &[e("select", "value.v1", "on_selected", "ValueEvent { value: ui.{n}.get_selection() }")]),
    c!("wx.checklistbox", "CheckListBox", Additional, "CheckListBox", "checks", "check group list", (160, 112), 0, "CheckListBox::builder(&{p}).build();\n{n}.append({item})", &[ITEMS], &[e("select", "command.v1", "on_selected", "ClickEvent")]),
    c!("wx.bitmapbutton", "BitmapButton", Additional, "BitmapButton", "image_button", "icon speed button", (40, 40), 0, "BitmapButton::builder(&{p}).with_bitmap(Some(art({art}))).build()", &[p("art", Ty::Text, "open", "Stock icon: new, open, save, cut, copy, paste, undo, redo, delete, find, help, ok, cancel")], CLICK),
    c!("wx.staticline", "StaticLine", Additional, "StaticLine", "line", "bevel separator divider", (200, 4), 0, "StaticLine::builder(&{p}).build()", &[], &[]),
    c!("wx.hyperlink", "Hyperlink", Additional, "HyperlinkCtrl", "link", "url web hyperlink", (160, 24), 0, "HyperlinkCtrl::builder(&{p}).with_label({label}).with_url({url}).build()", &[LABEL, p("url", Ty::Text, "https://example.org", "Address opened on click")], &[]),
    c!("wx.searchctrl", "SearchCtrl", Additional, "SearchCtrl", "search", "find filter", (200, 28), 0, "SearchCtrl::builder(&{p}).with_value({value}).build()", &[VALUE], &[e("search", "text.v1", "on_search_button_clicked", "TextChangedEvent { value: ui.{n}.get_value() }")]),
    c!("wx.spinctrl", "SpinCtrl", Additional, "SpinCtrl", "spin", "number integer updown", (120, 28), 0, "SpinCtrl::builder(&{p}).with_range({min}, {max}).with_initial_value({value}).build()", &[MIN, MAX, NUMBER], &[e("change", "value.v1", "on_value_changed", "ValueEvent { value: ui.{n}.value() }")]),
    c!("wx.spindouble", "SpinCtrlDouble", Additional, "SpinCtrlDouble", "decimal", "float spin decimal", (120, 28), 0, "SpinCtrlDouble::builder(&{p}).with_range({min}f64, {max}f64).with_initial_value({value}f64).build()", &[MIN, MAX, NUMBER], &[e("change", "command.v1", "on_value_changed", "ClickEvent")]),
    c!("wx.slider", "Slider", Common, "Slider", "slider", "trackbar range", (200, 32), 0, "Slider::builder(&{p}).with_min_value({min}).with_max_value({max}).with_value({value}).build()", &[MIN, MAX, NUMBER], &[e("change", "value.v1", "on_slider", "ValueEvent { value: ui.{n}.value() }")]),
    c!("wx.gauge", "Gauge", Common, "Gauge", "gauge", "progress bar", (200, 20), 0, "Gauge::builder(&{p}).with_range({range}).build();\n{n}.set_value({value})", &[p("range", Ty::Int(1, 1_000_000), "100", "Maximum value"), p("value", Ty::Int(0, 1_000_000), "40", "Current value")], &[]),
    c!("wx.treectrl", "TreeCtrl", Common, "TreeCtrl", "tree", "tree view hierarchy", (200, 160), 0, "TreeCtrl::builder(&{p}).build();\nfill_tree(&{n}, &[{items}])", &[p("items", Ty::List, "", "Paths such as Root, Root/Child")], &[e("select", "command.v1", "on_selection_changed", "ClickEvent")]),
    c!("wx.listctrl", "ListCtrl", Common, "ListCtrl", "report", "list view columns table", (320, 160), 0, "ListCtrl::builder(&{p}).with_style(ListCtrlStyle::Report).build();\nadd_columns(&{n}, &[{items}])", &[p("items", Ty::List, "", "Column headings")], &[e("select", "command.v1", "on_item_selected", "ClickEvent")]),
    c!("wx.grid", "Grid", Common, "Grid", "grid", "string grid spreadsheet table", (360, 180), 0, "Grid::builder(&{p}).build();\n{n}.create_grid({rows}, {cols}, GridSelectionMode::Cells)", &[p("rows", Ty::Int(1, 10_000), "5", "Row count"), p("cols", Ty::Int(1, 200), "3", "Column count")], &[]),
    c!("wx.calendar", "Calendar", Pickers, "CalendarCtrl", "calendar", "calendar month", (240, 180), 0, "CalendarCtrl::builder(&{p}).build()", &[], &[e("select", "command.v1", "on_selection_changed", "ClickEvent")]),
    c!("wx.datepicker", "DatePicker", Pickers, "DatePickerCtrl", "date", "date time picker", (140, 28), 0, "DatePickerCtrl::builder(&{p}).build()", &[], &[e("change", "command.v1", "on_date_changed", "ClickEvent")]),
    c!("wx.timepicker", "TimePicker", Pickers, "TimePickerCtrl", "time", "time clock picker", (120, 28), 0, "TimePickerCtrl::builder(&{p}).build()", &[], &[e("change", "command.v1", "on_time_changed", "ClickEvent")]),
    c!("wx.colourpicker", "ColourPicker", Pickers, "ColourPickerCtrl", "colour", "color button", (104, 32), 0, "ColourPickerCtrl::builder(&{p}).build()", &[], &[e("change", "command.v1", "on_colour_changed", "ClickEvent")]),
    c!("wx.filepicker", "FilePicker", Pickers, "FilePickerCtrl", "file", "filename edit browse", (260, 30), 0, "FilePickerCtrl::builder(&{p}).with_path({path}).build()", &[PATH], &[e("change", "command.v1", "on_file_changed", "ClickEvent")]),
    c!("wx.dirpicker", "DirPicker", Pickers, "DirPickerCtrl", "folder", "directory edit browse", (260, 30), 0, "DirPickerCtrl::builder(&{p}).with_path({path}).build()", &[PATH], &[e("change", "command.v1", "on_dir_changed", "ClickEvent")]),
    c!("wx.fontpicker", "FontPicker", Pickers, "FontPickerCtrl", "font", "font button", (160, 32), 0, "FontPickerCtrl::builder(&{p}).build()", &[], &[e("change", "command.v1", "on_font_changed", "ClickEvent")]),
    c!("wx.panel", "Panel", Containers, "Panel", "panel", "container frame", (240, 160), 1, "Panel::builder(&{p}).build()", &[COLUMNS], &[]),
    c!("wx.scrolled", "ScrollBox", Containers, "ScrolledWindow", "scroll", "scroll box scrolled window", (240, 160), 1, "ScrolledWindow::builder(&{p}).build();\n{n}.set_scroll_rate(8, 8)", &[COLUMNS], &[]),
    c!("wx.staticbox", "GroupBox", Containers, "StaticBox", "group", "group box static", (240, 160), 1, "StaticBox::builder(&{p}).with_label({label}).build()", &[LABEL, COLUMNS], &[]),
    c!("wx.notebook", "Notebook", Containers, "Notebook", "pages", "page control tabs", (320, 220), 1, "Notebook::builder(&{p}).build()", &[p("selection", Ty::Int(0, 1000), "0", "Page shown in the designer and at startup")], &[e("pageChanged", "command.v1", "on_page_changed", "ClickEvent")]),
    c!("wx.page", "Page", Frame, "Panel", "page", "tab sheet", (320, 196), 1, "Panel::builder(&{p}).build();\n{p}.add_page(&{n}, {title}, false, None)", &[TITLE], &[]),
    c!("wx.splitter", "Splitter", Containers, "SplitterWindow", "split", "splitter panes", (320, 200), 1, "SplitterWindow::builder(&{p}).build()", &[VERTICAL, p("sash", Ty::Int(16, 8192), "140", "Splitter position")], &[]),
    c!("wx.menubar", "MainMenu", System, "MenuItems", "menu", "main menu bar", (32, 32), 2, "menu_bar(&{root}, &[{items}])", &[p("items", Ty::List, "", "Paths: &File/New\\tCtrl+N|&File/-|&Help/About")], &[e("command", "select.v1", "on_command", "value")]),
    c!("wx.toolbar", "ToolBar", System, "ToolItems", "tools", "tool bar", (32, 32), 2, "tool_bar(&{root}, &[{items}])", &[p("items", Ty::List, "", "Captions; - is a separator. new, open, save and others get stock icons")], &[e("command", "select.v1", "on_command", "value")]),
    c!("wx.statusbar", "StatusBar", System, "StatusBar", "status", "status bar", (32, 32), 2, "{root}.create_status_bar({fields}, 0, -1, {n:lit});\n{n}.set_status_text({text}, 0)", &[p("fields", Ty::Int(1, 16), "1", "Field count"), p("text", Ty::Text, "Ready", "Text of the first field")], &[]),
    c!("wx.timer", "Timer", System, "RadTimer", "timer", "timer interval", (32, 32), 2, "RadTimer::new(&{root}, {interval}, {enabled})", &[p("interval", Ty::Int(10, 86_400_000), "1000", "Milliseconds between ticks"), p("enabled", Ty::Bool, "true", "Start with the form")], &[e("tick", "command.v1", "on_tick", "ClickEvent")]),
    c!("wx.opendialog", "OpenDialog", System, "OpenDialog", "open_dialog", "file open dialog", (32, 32), 2, "OpenDialog::new(&{root}, {title}, {filter})", &[TITLE, FILTER], &[]),
    c!("wx.savedialog", "SaveDialog", System, "SaveDialog", "save_dialog", "file save dialog", (32, 32), 2, "SaveDialog::new(&{root}, {title}, {filter})", &[TITLE, FILTER], &[]),
    c!("wx.dirdialog", "DirDialog", System, "DirectoryDialog", "dir_dialog", "folder directory dialog", (32, 32), 2, "DirectoryDialog::new(&{root}, {title})", &[TITLE], &[]),
    c!("wx.messagedialog", "MessageBox", System, "MessageBox", "message", "message confirm dialog", (32, 32), 2, "MessageBox::new(&{root}, {title}, {text})", &[TITLE, p("text", Ty::Text, "", "Message shown")], &[]),
];

pub fn find(kind: &str) -> Option<&'static Component> {
    COMPONENTS.iter().find(|c| c.kind == kind)
}

pub fn palette() -> impl Iterator<Item = &'static Component> {
    COMPONENTS.iter().filter(|c| c.group != Group::Frame)
}

pub fn event_type(signature: &str) -> &'static str {
    match signature {
        "text.v1" => "TextChangedEvent",
        "toggle.v1" => "ToggleEvent",
        "select.v1" => "SelectEvent",
        "value.v1" => "ValueEvent",
        _ => "ClickEvent",
    }
}

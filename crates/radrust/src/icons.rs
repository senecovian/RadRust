use wxdragon::bitmap_bundle::BitmapBundle;
use wxdragon::prelude::*;

const BOX: &str = "<rect x='3' y='7' width='18' height='10' rx='2'/>";
const PAGE: &str = "<path d='M6 3h8l4 4v14H6z M14 3v4h4'/>";
const FOLDER: &str = "<path d='M3 6h6l2 2h10v11H3z'/>";
const WINDOW: &str = "<rect x='3' y='4' width='18' height='16' rx='1'/><path d='M3 9h18'/>";

fn body(name: &str) -> String {
    let s = match name {
        "new" => return format!("{PAGE}<path class='a' d='M12 11v6M9 14h6'/>"),
        "open" => FOLDER,
        "save" => "<path d='M4 4h13l3 3v13H4z'/><path class='a' d='M8 4v5h7V4M8 20v-6h8v6'/>",
        "form" => return format!("{WINDOW}<path class='a' d='M12 12v6M9 15h6'/>"),
        "undo" => "<path d='M9 7 4 12l5 5M4 12h10a6 6 0 0 1 6 6'/>",
        "redo" => "<path d='M15 7l5 5-5 5M20 12H10a6 6 0 0 0-6 6'/>",
        "toggle" => "<path d='M8 7l-5 5 5 5M16 7l5 5-5 5M14 4l-4 16'/>",
        "build" => "<path d='M14 4l6 6-3 3-6-6zM12 10l-8 8 2 2 8-8'/>",
        "run" => "<path class='g' d='M7 4l13 8-13 8z'/>",
        "stop" => "<path class='r' d='M6 6h12v12H6z'/>",
        "pointer" => "<path d='M6 3l12 11h-7l-4 6z'/>",
        "wx.statictext" => "<path d='M5 19 12 5l7 14M8 14h8'/>",
        "wx.button" => return format!("{BOX}<path class='a' d='M8 12h8'/>"),
        "wx.textctrl" => return format!("{BOX}<path class='a' d='M7 9v6M5.5 9h3M5.5 15h3'/>"),
        "wx.checkbox" => "<rect x='4' y='4' width='16' height='16' rx='2'/><path class='a' d='M8 12l3 3 5-6'/>",
        "wx.radiobutton" => "<circle cx='12' cy='12' r='8'/><circle class='f' cx='12' cy='12' r='3.5'/>",
        "wx.togglebutton" => "<rect x='3' y='7' width='18' height='10' rx='5'/><circle class='f' cx='16' cy='12' r='3'/>",
        "wx.listbox" => "<rect x='4' y='4' width='16' height='16'/><path class='a' d='M7 8h10M7 12h10M7 16h7'/>",
        "wx.combobox" => return format!("{BOX}<path class='a' d='M13 11l2.5 2.5L18 11M6 9v6'/>"),
        "wx.choice" => return format!("{BOX}<path class='a' d='M13 11l2.5 2.5L18 11'/>"),
        "wx.radiobox" => "<rect x='3' y='4' width='18' height='16'/><circle class='a' cx='8' cy='9' r='2'/><circle class='a' cx='8' cy='15' r='2'/><path d='M12 9h6M12 15h6'/>",
        "wx.checklistbox" => "<path class='a' d='M3 7l2 2 3-4M3 16l2 2 3-4'/><path d='M11 7h10M11 16h10'/>",
        "wx.bitmapbutton" => "<rect x='3' y='3' width='18' height='18' rx='3'/><path class='a' d='M6 17l4-5 3 3 2-2 3 4z'/>",
        "wx.staticline" => "<path d='M3 12h18'/><path class='a' d='M3 9v6M21 9v6'/>",
        "wx.hyperlink" => "<path class='a' d='M10 14a4 4 0 0 0 6 0l3-3a4 4 0 0 0-6-6l-1 1M14 10a4 4 0 0 0-6 0l-3 3a4 4 0 0 0 6 6l1-1'/>",
        "wx.searchctrl" | "find" => "<circle cx='10' cy='10' r='6'/><path class='a' d='M15 15l5 5'/>",
        "wx.spinctrl" | "wx.spindouble" => return format!("{BOX}<path class='a' d='M15 11l2-2 2 2M15 13l2 2 2-2'/>"),
        "wx.slider" => "<path d='M3 12h18'/><rect class='f' x='8' y='6' width='4' height='12' rx='1'/>",
        "wx.gauge" => return format!("{BOX}<path class='f' d='M5 9h8v6H5z'/>"),
        "wx.treectrl" => "<path d='M5 4v14h5M5 10h5'/><path class='a' d='M3 4h6M12 10h8M12 18h8'/>",
        "wx.listctrl" => "<rect x='3' y='4' width='18' height='16'/><path class='a' d='M3 9h18'/><path d='M10 4v16M3 14h18'/>",
        "wx.grid" => "<rect x='3' y='4' width='18' height='16'/><path d='M3 9.3h18M3 14.6h18M9 4v16M15 4v16'/>",
        "wx.calendar" | "wx.datepicker" => "<rect x='3' y='5' width='18' height='16'/><path class='a' d='M3 10h18M8 3v4M16 3v4'/><path d='M7 14h3M14 14h3M7 17h3'/>",
        "wx.timepicker" | "wx.timer" => "<circle cx='12' cy='12' r='9'/><path class='a' d='M12 6v6l4 3'/>",
        "wx.colourpicker" => "<circle cx='12' cy='12' r='9'/><circle class='r' cx='9' cy='9' r='2'/><circle class='g' cx='15' cy='9' r='2'/><circle class='f' cx='12' cy='16' r='2'/>",
        "wx.filepicker" | "wx.opendialog" => return format!("{PAGE}<path class='a' d='M9 14h6M12 11l3 3-3 3'/>"),
        "wx.savedialog" => return format!("{PAGE}<path class='a' d='M12 10v7M9 14l3 3 3-3'/>"),
        "wx.dirpicker" | "wx.dirdialog" => return format!("{FOLDER}<path class='a' d='M8 14h8'/>"),
        "wx.fontpicker" => "<path d='M4 19 10 5l6 14M6.5 14h7'/><path class='a' d='M17 10h5M19.5 10v9'/>",
        "wx.panel" => "<rect x='3' y='4' width='18' height='16' stroke-dasharray='3 2'/>",
        "wx.scrolled" => "<rect x='3' y='4' width='18' height='16'/><path d='M16 4v16'/><path class='a' d='M18.5 8v6'/>",
        "wx.staticbox" => "<path d='M5 7H3v13h18V7h-8'/><path class='a' d='M7 7h4'/>",
        "wx.notebook" => "<path d='M3 8h18v12H3z'/><path class='a' d='M3 8V4h7v4M10 4h6v4'/>",
        "wx.splitter" => "<rect x='3' y='4' width='18' height='16'/><path class='a' d='M12 4v16'/>",
        "wx.menubar" => "<path d='M3 6h18M3 11h9v9H3z'/><path class='a' d='M5 14h5M5 17h5'/>",
        "wx.toolbar" => "<rect x='3' y='8' width='18' height='8'/><path class='f' d='M5 10h4v4H5zM10 10h4v4h-4zM15 10h4v4h-4z'/>",
        "wx.statusbar" => "<rect x='3' y='4' width='18' height='16'/><path class='a' d='M3 16h18M6 18h6'/>",
        "wx.messagedialog" => "<path d='M3 4h18v13h-8l-5 4v-4H3z'/><path class='a' d='M12 7v5M12 14.5v.5'/>",
        _ => WINDOW,
    };
    s.into()
}

pub fn icon(name: &str, size: i32, dark: bool) -> BitmapBundle {
    let fg = if dark { "#d8dee6" } else { "#343a42" };
    let svg = format!("<svg xmlns='http://www.w3.org/2000/svg' width='24' height='24' viewBox='0 0 24 24'><style>.a{{stroke:#4aa3ff}}.f{{fill:#4aa3ff;stroke:none}}.g{{fill:#4cc270;stroke:none}}.r{{fill:#ef5f5f;stroke:none}}</style><g fill='none' stroke='{fg}' stroke-width='1.6' stroke-linecap='round' stroke-linejoin='round'>{}</g></svg>", body(name));
    let svg = svg.replace("class='a'", "stroke='#4aa3ff'").replace("class='f'", "fill='#4aa3ff' stroke='none'").replace("class='g'", "fill='#4cc270' stroke='none'").replace("class='r'", "fill='#ef5f5f' stroke='none'");
    BitmapBundle::from_svg_text(&svg, Size::new(size, size)).unwrap_or_default()
}

use std::fmt::Write;

use crate::{ControlKind, Form, Result};

/// Produces a standalone resource script with dialog resource ID 101.
pub fn resource(form: &Form) -> Result<String> {
    form.validate()?;
    let mut output = String::new();
    writeln!(output, "#pragma code_page(65001)\n#include <windows.h>\n").unwrap();
    writeln!(output, "101 DIALOGEX 0, 0, {}, {}", form.width, form.height).unwrap();
    writeln!(
        output,
        "STYLE DS_SETFONT | WS_POPUP | WS_CAPTION | WS_SYSMENU"
    )
    .unwrap();
    writeln!(output, "CAPTION {}", quoted(&form.title)).unwrap();
    writeln!(output, "FONT 9, \"Segoe UI\"\nBEGIN").unwrap();
    for (index, control) in form.controls.iter().enumerate() {
        let (class, style) = match control.kind {
            ControlKind::Label => ("STATIC", "SS_LEFT | SS_NOPREFIX"),
            ControlKind::TextInput => ("EDIT", "WS_TABSTOP | WS_BORDER | ES_AUTOHSCROLL"),
            ControlKind::Button => ("BUTTON", "WS_TABSTOP | BS_PUSHBUTTON"),
            ControlKind::Checkbox => ("BUTTON", "WS_TABSTOP | BS_AUTOCHECKBOX"),
        };
        let bounds = control.bounds;
        writeln!(output, "    // {}", control.id).unwrap();
        writeln!(
            output,
            "    CONTROL {}, {}, \"{}\", {}, {}, {}, {}, {}",
            quoted(&control.text),
            1000 + index,
            class,
            style,
            bounds.x,
            bounds.y,
            bounds.width,
            bounds.height
        )
        .unwrap();
    }
    writeln!(output, "END").unwrap();
    Ok(output)
}

fn quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\"\""))
}

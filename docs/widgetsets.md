---
title: RadRust widgetset plan
description: Native desktop controls, portable mappings, and mainstream framework coverage
---

Offer two starting profiles. **Platform defaults** uses Win32 on Windows, GTK 4 on Linux, and AppKit on macOS. **Qt Widgets** uses Qt 6 Widgets across all three. Win32 and AppKit use OS controls. GTK and Qt instantiate their toolkit's own controls with its styling and behavior. Every pair of toolkit and OS in these profiles is a first cross-platform release target.

## Required widgetsets

| Widgetset | Initial targets | Resource and integration plan |
| --- | --- | --- |
| Win32 | Windows | Use the `windows` crate, generate `DIALOGEX` resources, and compile `.rc` files with the Windows SDK using `embed-resource`. Retain native control IDs for command messages and accessibility. Prototype native resize behavior, dialog navigation, and DPI transitions. [windows-rs](https://github.com/microsoft/windows-rs) · [DIALOGEX resources](https://learn.microsoft.com/en-us/windows/win32/menurc/dialogex-resource) · [embed-resource](https://docs.rs/crate/embed-resource/latest) |
| GTK 4 | Linux | Use gtk-rs `gtk4`, `gio`, and `glib-build-tools`. Generate GtkBuilder `.ui` XML and embed it as a GResource for release builds. Instantiate widgets with `gtk4::Builder` and map native signals into Rust handlers. [GtkBuilder](https://docs.gtk.org/gtk4/class.Builder.html) · [gtk-rs resources](https://gtk-rs.org/gtk4-rs/stable/latest/book/composite_templates.html) |
| AppKit | macOS | Use `objc2` and `objc2-app-kit`. Prototype generating `.xib` files, compiling them using Xcode's `ibtool`, and loading `NSNib` from the app bundle. Verify archive compatibility with the chosen Xcode versions and main-thread event and view lifetimes on macOS. [objc2](https://github.com/madsmtm/objc2) · [NSNib](https://developer.apple.com/documentation/appkit/nsnib) |
| Qt 6 Widgets | Windows, Linux, macOS | Generate Qt Designer `.ui` XML. Use `uic` and CMake for the app, and test `QUiLoader` for preview. Keep Qt ownership and signal connections in a small C++ adapter with a typed `cxx` bridge to Rust. Evaluate CXX-Qt for deeper Qt interop when needed. [Qt Designer forms](https://doc.qt.io/qt-6/designer-using-a-ui-file.html) · [CXX](https://cxx.rs/) · [CXX-Qt](https://github.com/KDAB/cxx-qt) |

Qualify the initial host builds on Windows x64, Linux x64, and macOS arm64. Select supported OS releases and pin concrete SDK versions at the first successful build on each host. Check the matching C++ ABI for each Qt distribution. Publish the exact combinations that pass, including the package runtime dependencies and toolkit distribution terms.

## Portable control profile

| Shared control or layout | Win32 | GTK 4 | AppKit | Qt Widgets |
| --- | --- | --- | --- | --- |
| Form or dialog | `DIALOGEX` window | `GtkWindow` with modal behavior where requested | `NSWindow` or `NSPanel` | `QWidget` or `QDialog` |
| Label | `STATIC` | `GtkLabel` | Label-style `NSTextField` | `QLabel` |
| Single-line text input | `EDIT` | `GtkEntry` | Editable `NSTextField` | `QLineEdit` |
| Push button | `BUTTON` with push-button style | `GtkButton` | Push-style `NSButton` | `QPushButton` |
| Two-state checkbox | `BUTTON` with auto-checkbox style | `GtkCheckButton` | Checkbox-style `NSButton` | `QCheckBox` |
| Single-choice dropdown | `COMBOBOX` with dropdown-list style | `GtkDropDown` | `NSPopUpButton` | `QComboBox` |
| Row or column | Resize layout over resource-defined controls | `GtkBox` | `NSStackView` | `QBoxLayout` |
| Grid | Resize layout over resource-defined controls | `GtkGrid` | `NSGridView` | `QGridLayout` |

The shared contract covers editable text, checked state, item selection by stable key, visibility, enabled state, label association, focus order, default buttons, and logical layout sizes. Define which interactions deliver an event and test that each user gesture produces the expected event once. Use content measurements on each widgetset so longer strings grow or wrap according to the form's layout. Grow the shared palette with tabs, lists, menus, toolbars, and common file dialogs after the same behavioral contract passes on all required widgetsets.

Keep larger differences optional. An AppKit-specific panel, a libadwaita preferences row, or a custom Qt widget can declare its target scope and an alternative for other targets. The inspector explains which profile will use that component. A project can add a framework without removing capabilities from an existing portable form. [libadwaita API](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/)

## Additional mainstream frameworks

The expansion track covers widely used desktop toolkits with a practical Rust integration. Each uses the same designer and form contract, with specific capabilities and resource output. Keep representative sample projects for each rendering model and qualify support by toolkit, OS, SDK, and operation.

| Framework | Adapter approach and qualification |
| --- | --- |
| wxWidgets | First candidate for another traditional cross-platform widgetset. Prototype the shared form with wxWidgets XRC resources and the `wxdragon` bindings. Verify the supported Rust target and build dependencies on each host. [wxDragon](https://github.com/AllenDang/wxDragon) |
| FLTK | Use `fltk-rs` controls and evaluate FLUID-compatible output. Check layout behavior, keyboard navigation, and the accessibility baseline. [fltk-rs](https://github.com/fltk-rs/fltk-rs) |
| Qt Quick | Generate `.qml` layouts and expose Rust-backed state and events through CXX-Qt. Qualify against Qt Quick Controls independently from the Qt Widgets adapter. [Qt Quick](https://doc.qt.io/qt-6/qtquick-index.html) · [CXX-Qt](https://github.com/KDAB/cxx-qt) |
| Slint | Generate `.slint` resources and use `slint-build`. Adapt properties and callbacks and verify preview fidelity, accessibility, and redistribution terms. [Slint layouts](https://docs.slint.dev/latest/docs/slint/guide/language/coding/positioning-and-layouts/) · [Slint Viewer](https://docs.slint.dev/latest/docs/slint/guide/tooling/slint-viewer/) · [Slint license options](https://slint.dev/pricing) |
| Iced | Project the form and event bindings into Iced widgets and messages. Keep the form resource as the editable input and validate widget and focus behavior in the Iced preview. [Iced](https://github.com/iced-rs/iced) |
| egui | Generate an immediate-mode adapter over the declarative form. Key widget identity and application state by stable form IDs. Qualify keyboard, layout, and accessibility behavior for supported controls. [egui](https://github.com/emilk/egui) |
| Tauri and Dioxus Desktop | Qualify separate WebView adapters. Generate HTML and CSS resources for a Tauri template with typed Rust commands, and RSX components for Dioxus. Test on the actual system WebViews and report UI capabilities per target. [Tauri architecture](https://v2.tauri.app/concept/architecture/) · [Dioxus](https://github.com/DioxusLabs/dioxus) |
| GPUI | Evaluate a renderer adapter after verifying SDK stability, desktop targets, and which focus and accessibility behavior can meet the portable profile. [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) |
| WinUI 3 | Investigate a maintained Rust-compatible XAML host and packaging route. Microsoft's experimental `windows-app-rs` is archived, so start Windows support with Win32 and qualify the WinUI route independently. [Archived Microsoft experiment](https://github.com/microsoft/windows-app-rs) · [Windows App SDK and WinUI](https://github.com/microsoft/microsoft-ui-xaml/blob/main/docs/winappsdk-overview.md) |

An adapter qualifies for full design support by validating capabilities, building a generated project, previewing with the actual toolkit, and passing the supported controls' layout, event, input, and accessibility tests. Export-only support can ship with that label if it builds a normal project. Framework-specific handwritten source stays available through ordinary files and the framework's own extension points.

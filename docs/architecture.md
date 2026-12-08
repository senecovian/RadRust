---
title: RadRust technical plan
description: A portable form and control API, native widgetsets, and agent integration for a visual Rust IDE.
---

# Technical plan

## Architecture and target selection

Follow the Lazarus Component Library model. The designer edits a toolkit-independent form. A small RadRust Controls library exposes the shared values, events, and operations that application Rust code uses. A widgetset adapter translates that interface into controls from the selected toolkit and owns its event loop, widget lifetimes, and layout integration. The designer and optional agent use the same form model. [Lazarus widgetset architecture](https://wiki.freepascal.org/IDE_Window%3A_Configure_Build_Lazarus) · [LCL widgetset list](https://lazarus-ccr.sourceforge.io/docs/lcl/lclplatformdef/lclplatformdirnames.html)

Use the **portable control profile** by default. It defines a versioned form format and Rust API for the controls and behavior supported by every selected widgetset. Developers can choose the system or desktop widgetset separately for each platform, or choose **Qt 6 Widgets as a shared toolkit** across supported platforms. Qt builds use actual Qt widgets and platform styles. Win32 and AppKit builds use their respective OS controls, and GTK builds use GTK controls. Publish support by OS, architecture, and widgetset after testing that combination. [Qt supported platforms](https://doc.qt.io/qt-6/supported-platforms.html)

Select one widgetset per binary at build time. For the prototype, put shared forms and Rust application logic in one Cargo workspace and use separate Win32 and Qt binary packages. The Win32 package can build with the Windows SDK on a machine without Qt. The Qt package uses its own SDK and deployment tools. Keep backend dependencies, resource compilers, and toolkit headers in their adapter packages. A missing SDK or unsupported widgetset and platform pairing should produce a specific diagnostic. Add host and target build profiles after both Windows packages work.

| Widgetset | Initial target | Resources and libraries |
| --- | --- | --- |
| **Win32** | Windows x64, first proof | Use Microsoft's `windows` crate for controls and messages. Generate a `DIALOGEX` `.rc` resource for the reference form, compile it with the Windows SDK through `embed-resource`, and instantiate real child controls. Use the adapter for resize layout, focus, and DPI behavior. [windows-rs](https://github.com/microsoft/windows-rs) · [DIALOGEX](https://learn.microsoft.com/en-us/windows/win32/menurc/dialogex-resource) · [embed-resource](https://docs.rs/crate/embed-resource/latest) |
| **Qt 6 Widgets** | Windows x64 in the same proof, then Linux and macOS when verified | Generate Qt Designer `.ui` resources and compile them with `uic` for exported applications. Use a small C++ Qt Widgets adapter with `cxx` bindings and a CMake build for the adapter. Keep the Rust-facing API typed and narrow. CXX-Qt is an option if a later integration needs Rust-defined `QObject` types. Its current QWidget support requires C++ integration. [Qt Designer forms](https://doc.qt.io/qt-6/designer-using-a-ui-file.html) · [CXX](https://cxx.rs/) · [CXX-Qt bindings comparison](https://github.com/KDAB/cxx-qt#comparison-to-other-rust-qt-bindings) |
| **GTK 4** | Linux, after the first two widgetsets establish the contract | Use `gtk4`, `gio`, and `glib-build-tools` from gtk-rs. Generate GtkBuilder `.ui` resources, embed them with GResource, and load them with `gtk4::Builder`. GTK and Qt have distinct `.ui` schemas. [GtkBuilder API](https://gtk-rs.org/gtk4-rs/stable/latest/docs/gtk4/struct.Builder.html) · [GTK application resources](https://gtk-rs.org/gtk4-rs/stable/latest/book/composite_templates.html#resources) |
| **AppKit** | macOS, after the initial desktop workflow | Use `objc2` and `objc2-app-kit`. Prototype `.xib` resources compiled with Xcode's `ibtool` and loaded with `NSNib`. Validate bundle resources, native focus, and main-thread lifetime management before adopting the generator. [AppKit bindings](https://docs.rs/objc2-app-kit/) · [NSNib](https://developer.apple.com/documentation/appkit/nsnib) |

Evaluate `native-gui` during the prototype as a possible source of reusable adapter or test code. It already targets Win32, GTK 4, and AppKit and documents a headless backend. Check whether it can host resource-instantiated widgets, expose the events RadRust needs, and coexist with an explicit Qt Widgets adapter. Keep its APIs out of the portable form contract until this is proven. [native-gui documentation](https://docs.rs/native-gui/latest/native_gui/)

Use Qt Widgets Designer `.ui` files for the IDE shell in the prototype. That reuses Qt's forms and tooling for the shell, inspector, and panels while preserving independent build targets for exported apps. Custom drawing is appropriate for the designer's insertion guides and selection handles. Start with external Rust editor handoff. To add a platform, qualify an existing widgetset there or implement another adapter and run the same contract tests before advertising support.

## Portable controls and toolkit extensions

| Portable control or layout | Win32 | Qt 6 Widgets | GTK 4 | AppKit |
| --- | --- | --- | --- | --- |
| Form window | Modeless dialog | `QDialog` | `GtkWindow` | `NSWindow` |
| Label | `STATIC` | `QLabel` | `GtkLabel` | Label-style `NSTextField` |
| Single-line input | `EDIT` | `QLineEdit` | `GtkEntry` | Editable `NSTextField` |
| Push button | `BUTTON` with push-button style | `QPushButton` | `GtkButton` | Push-style `NSButton` |
| Two-state checkbox | `BUTTON` with automatic checkbox style | `QCheckBox` | `GtkCheckButton` | Checkbox-style `NSButton` |
| Row or column | Adapter layout over child windows | `QBoxLayout` | `GtkBox` | `NSStackView` |

Define the common denominator by behavior. Start with text and checked values, visibility, enabled state, label associations, explicit tab order, padding, spacing, alignment, minimum size, and expansion. Specify which controls can receive focus and when an activation, text-change, or checked-change event fires. A change initiated by the user fires its event once. Setting the same value or updating a value through the shared Rust API should avoid feedback loops. Control appearance, font metrics, and keyboard conventions follow the target toolkit. Test content fit, ordering, and behavior on every target.

Expose widgetset-specific features through namespaced properties or controls and a capability registry. The inspector shows the selected widgetset and indicates when a change narrows portability. Target validation identifies the exact control, property, and incompatible widgetset before building. A widgetset-specific control can use an explicit per-target alternative or a deliberate omission when configured by the developer. Preserve extension data when opening or re-saving a form on another widgetset.

## Forms, layout, and history

Store each designer-managed form in one versioned `.radform.json` file. Give the form and each node a stable ID that survives moves and renames. A node records its type, name, typed properties, children, layout values, and event bindings. Use the capability registry for the palette, inspector, validation, and generation. Keep the form as the source for every derived toolkit resource and keep widgetset selection in the project's build profiles.

Start with row and column layouts, padding, alignment, spacing, and sizing policies. Dragging into a layout reorders or reparents nodes. Show the insertion point before committing. Provide keyboard equivalents through the object tree. Reserve a property row for controls and labels that are visible. Hide inapplicable rows, and collapse panels when they have no content so unused labels leave no gaps. Check resize behavior, longer text, keyboard focus order, and 100%, 150%, and 200% Windows display scaling.

Represent user edits as typed commands such as insert widget, move widget, set property, and bind event. Validate parent and child relationships, IDs, value types, references, and event signatures before applying a transaction. Group a drag or a batch of approved agent operations as one undo step. Save stable, human-readable JSON using fixed key and property ordering while preserving child order. Save using a same-directory atomic replacement strategy tested on Windows. Detect external changes before overwriting a file and offer reload or review if the in-memory revision is stale. Reject unsupported schema versions with a clear message and add explicit migrations as the schema evolves.

## Generation, preview, and Rust events

Generate the selected toolkit's resources and a stable mapping from form IDs to native control identifiers. Use deterministic output for meaningful Git diffs. Keep user-owned Rust files and manual toolkit resources in separate paths from generated artifacts. If developers check generated files into Git, detect outside edits and present a conflict before replacing them. Each backend uses its normal resource tooling. The Win32 adapter converts between logical layout units, dialog units, and pixels as appropriate and handles changes to DPI and available space. [Win32 dialog units](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-mapdialogrect) · [Windows high DPI](https://learn.microsoft.com/en-us/windows/win32/hidpi/high-dpi-desktop-application-development-on-windows)

Start with a separate preview window per active widgetset. Pass validated form data to the preview helper and build controls with the same adapter rules as the exported app. For live edits, prototype a Win32 in-memory dialog template and Qt's `QUiLoader` for generated `.ui` input. Use sample values and built-in controls in previews. Keep user app code out of the preview process. Return bounds and IDs to the designer for hit testing, compare preview and packaged forms, and retain the last valid preview when an edit fails. An unavailable widgetset should show why it cannot preview on that host. [Win32 in-memory dialogs](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-createdialogindirectparamw) · [QUiLoader](https://doc.qt.io/qt-6/quiloader.html)

Map a native push-button action to a shared `Clicked` event. Use stable IDs to bind it to a named handler in application-owned Rust. An Events inspector opens an existing handler or proposes a stub. A widget rename preserves the binding. Normalize native event payloads and keep platform handles, unsafe FFI, and callback lifetimes inside adapters. Dispatch UI changes on the widgetset's UI thread. The reference app reads the input value and updates a status label through the same typed API on Win32 and Qt.

## Cargo and editor integration

- Discover workspace members and executable targets with `cargo metadata`. Run `cargo check` and `cargo run` for the selected package and target. Parse JSON diagnostics where supported and resolve spans relative to the workspace. Stream process output without blocking UI work, show exit status, and support cancellation. [Cargo metadata](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html) · [Cargo external tools](https://doc.rust-lang.org/cargo/reference/external-tools.html)
- Open Rust files and diagnostics in an existing editor for the first release. If an integrated editor is warranted, use `rust-analyzer` over LSP for completion, definition navigation, and diagnostics. Add breakpoints, variables, and stepping later through DAP and a verified adapter such as `lldb-dap`, with a Windows smoke test before committing to it. [rust-analyzer](https://rust-analyzer.github.io/book/) · [Debug Adapter Protocol](https://microsoft.github.io/debug-adapter-protocol/) · [LLDB DAP](https://lldb.llvm.org/use/lldbdap.html)
- Export a standard Cargo workspace that builds after closing the IDE. It uses the small RadRust Controls runtime and the selected widgetset. Keep the designer, preview tooling, and agent integration out of the application runtime.

## AI agent integration

Use the official Rust SDK for Agent Client Protocol (ACP). Start with ACP v1 over stdio, a fake agent for tests, and one user-configured real agent such as Codex through `codex-acp`. ACP connects the IDE to the agent. Model Context Protocol (MCP) can later expose RadRust form tools to compatible agents. Test the value of the integration before adding a second adapter or a direct Codex App Server integration. [ACP protocol](https://agentclientprotocol.com/protocol/v1/overview) · [ACP Rust SDK](https://github.com/agentclientprotocol/rust-sdk) · [Codex ACP adapter](https://github.com/zed-industries/codex-acp) · [MCP architecture](https://modelcontextprotocol.io/specification/latest/architecture)

The user explicitly starts a session and sees what workspace and form context will be shared. Start with the selected form and node IDs, configured widgetsets and their capabilities, relevant Rust handler files, and recent build diagnostics. Credentials stay with the agent or its credential store. Surface the chosen provider and any remote data use before sending workspace content.

Ask for a proposed batch of typed form commands accompanied by any Rust diff. The first implementation can validate a structured proposal from the agent response. A later MCP tool can submit the same proposal directly. Run form changes through the same validation and undo history as canvas edits. Validate the entire batch for all configured targets, and show before and after previews for the active widgetset plus readable Rust and form diffs. Apply the accepted batch only against the reviewed workspace revision. If the files change during review, refresh the diff and validate again. Stage multi-file changes with backups and restore or report recovery if writes fail partway through.

Run the pilot agent under a tested provider sandbox or OS-enforced isolation. Only enable mediated reads for the chosen workspace and require an explicit choice before command execution. Keep the session in proposal mode with direct workspace writes disabled. An ACP permission prompt covers requests that pass through the client. Verify containment for any capability the agent process could exercise directly, including process launches and file access. If containment is unavailable on the target machine, keep the agent session disabled there until it passes the security checks. [ACP security considerations](https://agentclientprotocol.com/protocol/v1/security)

## Libraries to start with

| Need | Proposed dependency or tool |
| --- | --- |
| First two widgetsets | `windows` and `embed-resource` for Win32. `cxx`, CMake, and Qt 6 Widgets for Qt. Pin and test each SDK independently. |
| Forms and stable IDs | `serde`, `serde_json`, `uuid`, and `thiserror`. Add `schemars` when exposing the form or action schema to agents or external tools. [Serde](https://serde.rs/) · [uuid](https://docs.rs/uuid/) · [thiserror](https://docs.rs/thiserror/) · [schemars](https://docs.rs/schemars/) |
| Workspace, processes, and diagnostics | `cargo_metadata` for Cargo's formats, `tokio` for asynchronous child processes and I/O, and `tracing` for local diagnostics. Add `notify` when external edits need live refresh and test file replacement events on Windows. [cargo_metadata](https://docs.rs/cargo_metadata/) · [Tokio](https://docs.rs/tokio/) · [tracing](https://docs.rs/tracing/) · [notify](https://docs.rs/notify/) |
| Review and handoff | `similar` for line diffs, the system Git client for user-requested Git operations, and a configurable external editor. [similar](https://docs.rs/similar/) |
| Testing | Rust's test harness for form commands and migration, `tempfile` for workspace fixtures, golden files for generated `.rc` and `.ui`, a headless adapter for event tests, and native smoke tests for each published target. [tempfile](https://docs.rs/tempfile/) |

[Project home](index.md) · [Development roadmap](roadmap.md)

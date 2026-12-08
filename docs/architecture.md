---
title: RadRust technical plan
description: Shared project operations, native widgetsets, Rust tooling, and a standalone CLI for the complete IDE.
---

# Technical plan

## Architecture and target selection

Follow the Lazarus Component Library model. The designer and CLI operate on a toolkit-independent project and form model. A small RadRust Controls library exposes the shared values, events, and operations that application Rust code uses. A widgetset adapter translates that interface into controls from the selected toolkit and owns its event loop, widget lifetimes, and layout integration. The [product requirements](requirements.md) define the operations each interface must provide. [Lazarus widgetset architecture](https://wiki.freepascal.org/IDE_Window%3A_Configure_Build_Lazarus) · [LCL widgetset list](https://lazarus-ccr.sourceforge.io/docs/lcl/lclplatformdef/lclplatformdirnames.html)

Use the **portable control profile** by default. It defines a versioned form format and Rust API for the controls and behavior supported by every selected widgetset. Developers can choose the system or desktop widgetset separately for each platform, or choose **Qt 6 Widgets as a shared toolkit** across supported platforms. Qt builds use actual Qt widgets and platform styles. Win32 and AppKit builds use their respective OS controls, and GTK builds use GTK controls. Publish support by OS, architecture, and widgetset after testing that combination. [Qt supported platforms](https://doc.qt.io/qt-6/supported-platforms.html)

Select one widgetset per binary at build time. Keep shared forms and Rust application logic in one Cargo workspace and use a separate executable package for each widgetset. The Win32 package can build with the Windows SDK on a machine without Qt. The Qt package uses its own SDK and deployment tools. Keep backend dependencies, resource compilers, and toolkit headers in their adapter packages. Host and target profiles select the appropriate toolchain. A missing SDK or unsupported widgetset and platform pairing produces a specific diagnostic.

| Widgetset | Desktop targets | Resources and libraries |
| --- | --- | --- |
| **Win32** | Windows | Use Microsoft's `windows` crate for controls and messages. Generate `DIALOGEX` `.rc` resources, compile them with the Windows SDK through `embed-resource`, and instantiate real child controls. Use the adapter for resize layout, focus, and DPI behavior. [windows-rs](https://github.com/microsoft/windows-rs) · [DIALOGEX](https://learn.microsoft.com/en-us/windows/win32/menurc/dialogex-resource) · [embed-resource](https://docs.rs/crate/embed-resource/latest) |
| **Qt 6 Widgets** | Windows, Linux, and macOS | Generate Qt Designer `.ui` resources and compile them with `uic` for exported applications. Use a small C++ Qt Widgets adapter with `cxx` bindings and a CMake build for the adapter. Keep the Rust-facing API typed and narrow. Evaluate CXX-Qt for integrations that need Rust-defined `QObject` types. Its current QWidget support requires C++ integration. [Qt Designer forms](https://doc.qt.io/qt-6/designer-using-a-ui-file.html) · [CXX](https://cxx.rs/) · [CXX-Qt bindings comparison](https://github.com/KDAB/cxx-qt#comparison-to-other-rust-qt-bindings) |
| **GTK 4** | Linux | Use `gtk4`, `gio`, and `glib-build-tools` from gtk-rs. Generate GtkBuilder `.ui` resources, embed them with GResource, and load them with `gtk4::Builder`. GTK and Qt have distinct `.ui` schemas. [GtkBuilder API](https://gtk-rs.org/gtk4-rs/stable/latest/docs/gtk4/struct.Builder.html) · [GTK application resources](https://gtk-rs.org/gtk4-rs/stable/latest/book/composite_templates.html#resources) |
| **AppKit** | macOS | Use `objc2` and `objc2-app-kit`. Evaluate `.xib` resources compiled with Xcode's `ibtool` and loaded with `NSNib`. Verify bundle resources, native focus, and main-thread lifetime management. [AppKit bindings](https://docs.rs/objc2-app-kit/) · [NSNib](https://developer.apple.com/documentation/appkit/nsnib) |

Evaluate `native-gui` for reusable adapter or test code across Win32, GTK 4, and AppKit. Check support for resource-instantiated widgets, events, and an independent Qt Widgets adapter before integrating it. [native-gui documentation](https://docs.rs/native-gui/latest/native_gui/)

The desktop IDE shell uses declarative `.slint` files with the Winit backend and software renderer. Windows, Linux, and macOS share the shell and file dialogs. The design canvas renders the portable form model and handles placement, selection, and resizing. The Win32 preview and export use their native widgetset. Keep the CLI and exported apps independently buildable. To add a platform, qualify an existing widgetset there or implement another adapter and run the same contract tests before advertising support. [Slint Winit backend](https://docs.slint.dev/latest/docs/slint/guide/backends-and-renderers/backend_winit/) · [Slint licensing](https://github.com/slint-ui/slint/blob/master/LICENSES/LicenseRef-Slint-Royalty-free-2.0.md)

The shell uses the shared conventions of Delphi, WinForms, MFC, and Lazarus. Stock Slint Fluent menus, tabs, lists, and input controls supply the desktop chrome and theme. The project explorer and palette flank the form canvas and a compact properties and events inspector. Proposal comparison and review share the Design and Form JSON views. [Delphi Form Designer](https://docwiki.embarcadero.com/RADStudio/Athens/en/Form_Designer) · [WinForms Designer](https://learn.microsoft.com/en-us/visualstudio/get-started/csharp/tutorial-windows-forms-picture-viewer-controls?view=visualstudio) · [MFC Dialog Editor](https://learn.microsoft.com/en-us/cpp/windows/dialog-editor?view=msvc-170) · [Lazarus IDE](https://www.freepascal.org/~michael/articles/lazarus/lazarus.pdf#page=3) · [Slint widget styles](https://docs.slint.dev/latest/docs/slint/reference/std-widgets/style/)

## Portable controls and toolkit extensions

| Portable control or layout | Win32 | Qt 6 Widgets | GTK 4 | AppKit |
| --- | --- | --- | --- | --- |
| Form window | Modeless dialog | `QDialog` | `GtkWindow` | `NSWindow` |
| Label | `STATIC` | `QLabel` | `GtkLabel` | Label-style `NSTextField` |
| Single-line input | `EDIT` | `QLineEdit` | `GtkEntry` | Editable `NSTextField` |
| Push button | `BUTTON` with push-button style | `QPushButton` | `GtkButton` | Push-style `NSButton` |
| Two-state checkbox | `BUTTON` with automatic checkbox style | `QCheckBox` | `GtkCheckButton` | Checkbox-style `NSButton` |
| Single-choice selector | `COMBOBOX` in drop-down list mode | `QComboBox` | `GtkDropDown` | `NSPopUpButton` |
| Row or column | Adapter layout over child windows | `QBoxLayout` | `GtkBox` | `NSStackView` |

Define the common denominator by behavior. Specify text, checked and selected values, visibility, enabled state, label associations, explicit tab order, padding, spacing, alignment, minimum size, and expansion. Document which controls can receive focus and when an activation, text-change, selection-change, or checked-change event fires. A change initiated by the user fires its event once. Setting the same value or updating a value through the shared Rust API should avoid feedback loops. Control appearance, font metrics, and keyboard conventions follow the target toolkit. Test content fit, ordering, and behavior on every target.

Expose widgetset-specific features through namespaced properties or controls and a capability registry. The inspector shows the selected widgetset and indicates when a change narrows portability. Target validation identifies the exact control, property, and incompatible widgetset before building. A widgetset-specific control can use an explicit per-target alternative or a deliberate omission when configured by the developer. Preserve extension data when opening or re-saving a form on another widgetset.

## Forms, layout, and history

Store each designer-managed form in one versioned `.radform.json` file. Give the form and each node a stable ID that survives moves and renames. A node records its type, name, typed properties, children, layout values, and event bindings. Use the capability registry for the palette, inspector, validation, and generation. Keep the form as the source for every derived toolkit resource and keep widgetset selection in the project's build profiles.

Define row and column layouts, padding, alignment, spacing, and sizing policies. Store reusable control definitions and asset references in the project so every form and target can resolve them. Dragging into a layout reorders or reparents nodes. Show the insertion point before committing. Provide keyboard equivalents through the object tree. Hide inapplicable rows and collapse empty panels to avoid unused label space. Check resize behavior, longer text, keyboard focus order, and 100%, 150%, and 200% Windows display scaling.

Represent user edits as typed commands such as insert widget, move widget, set property, and bind event. Validate parent and child relationships, IDs, value types, references, and event signatures before applying a transaction. Group a drag or a batch of approved agent operations as one undo step. Save stable, human-readable JSON using fixed key and property ordering while preserving child order. Use atomic replacement for individual files and a recoverable journal for edits that span files. Persist project history so CLI calls and the IDE can undo or redo edits after a process restart. Use a write guard and workspace revision check when committing, and report a conflict if another process or external editor changed a relevant file. Reject unsupported schema versions with a clear message and provide explicit migrations.

## Generation, preview, and Rust events

Generate the selected toolkit's resources and a stable mapping from form IDs to native control identifiers. Use deterministic output for meaningful Git diffs. Keep user-owned Rust files and manual toolkit resources in separate paths from generated artifacts. If developers check generated files into Git, detect outside edits and present a conflict before replacing them. Each backend uses its normal resource tooling. The Win32 adapter converts between logical layout units, dialog units, and pixels as appropriate and handles changes to DPI and available space. [Win32 dialog units](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-mapdialogrect) · [Windows high DPI](https://learn.microsoft.com/en-us/windows/win32/hidpi/high-dpi-desktop-application-development-on-windows)

Run the selected widgetset in a preview helper callable by the IDE or CLI. Pass validated form data and sample values, and build controls with the same adapter rules as the exported app. Use a Win32 in-memory dialog template or Qt's `QUiLoader` for live updates. Keep user app handlers out of the preview process. Return bounds, stable IDs, accessibility information, and requested screenshot artifacts. The designer can use bounds and IDs for hit testing and retain the last successful preview when an edit fails. An unavailable native runner reports the required toolkit and host environment. [Win32 in-memory dialogs](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-createdialogindirectparamw) · [QUiLoader](https://doc.qt.io/qt-6/quiloader.html)

Map native notifications to shared events such as `Clicked`, using stable IDs to bind each event to a named handler in application-owned Rust. The inspector and CLI can resolve an existing handler or generate a stub. A widget rename preserves the binding. Normalize native event payloads and keep platform handles, unsafe FFI, and callback lifetimes inside adapters. Dispatch UI changes on the widgetset's UI thread.

## Cargo and editor integration

- Discover workspace members and executable targets with `cargo metadata`. Run Cargo checks, builds, tests, and applications for the selected package and target. Parse JSON diagnostics, resolve spans relative to the workspace, stream child process output, expose exit status, and support cancellation. [Cargo metadata](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html) · [Cargo external tools](https://doc.rust-lang.org/cargo/reference/external-tools.html)
- Use `rust-analyzer` over LSP for the integrated editor and CLI source queries. Use DAP and a tested per-platform adapter such as `lldb-dap` for breakpoints, stepping, and inspection. Drive DAP from either the interactive IDE or scripted CLI sessions. [rust-analyzer](https://rust-analyzer.github.io/book/) · [Debug Adapter Protocol](https://microsoft.github.io/debug-adapter-protocol/) · [LLDB DAP](https://lldb.llvm.org/use/lldbdap.html)
- Export a standard Cargo workspace that builds independently. It uses the small RadRust Controls runtime and the selected widgetset. Package it using that target's deployment tools and report output paths and runtime requirements. Keep the designer, preview tooling, and agent integration out of the application runtime. [Qt deployment](https://doc.qt.io/qt-6/deployment.html)

## Standalone CLI architecture

Use one Rust project service for GUI actions, CLI commands, and agent proposals. The service owns project queries, form and source edits, transactions, resource generation, and build and debug orchestration. CLI parsing and native IDE rendering call the same service operations. Keep pure project operations independent of the windowing toolkit. Launch native preview and UI-test helpers as subprocesses only for operations that need them.

Use `clap` for help and command parsing, `serde` for structured requests and responses, and `schemars` for discoverable schemas. Provide non-interactive arguments and file or standard-input payloads, with explicit workspace, widgetset, and target selection. Keep the CLI contract versioned separately from the form format. In machine-readable mode, emit one JSON result or a documented JSON Lines event stream. Wrap child process logs as events or route them to standard error so arbitrary output never corrupts the data stream. Report documented exit codes and structured error data, including revision conflicts, unsupported controls, missing SDKs, and failed builds. [clap](https://docs.rs/clap/latest/clap/) · [schemars](https://docs.rs/schemars/)

Expose a dry-run result with a diff and base revision. Apply against that revision under the project write guard. Use the persisted transaction history for undo and redo across interfaces. Support non-interactive project setup, review, authorization, diagnostics, timeouts, and cancellation. The [requirements](requirements.md#complete-cli-access) define parity for each command family.

## AI agent integration

External agents can use the standalone CLI directly. Use the official Rust SDK for Agent Client Protocol (ACP) to host configured agents in both the IDE and CLI. Use ACP v1 over stdio and verify production workflows with a real adapter such as Codex through `codex-acp`. If MCP tools are exposed, implement them through the same project service and proposal contract. [ACP protocol](https://agentclientprotocol.com/protocol/v1/overview) · [ACP Rust SDK](https://github.com/agentclientprotocol/rust-sdk) · [Codex ACP adapter](https://github.com/zed-industries/codex-acp) · [MCP architecture](https://modelcontextprotocol.io/specification/latest/architecture)

The caller explicitly starts a session and can inspect the workspace and form context it will share. Context includes selected forms and node IDs, configured widgetsets and their capabilities, relevant Rust handler files, and recent build diagnostics. Credentials stay with the agent or its credential store. Surface the chosen provider and any remote data use before sending workspace content.

Represent an agent proposal as a batch of typed form commands and any Rust diff. Validate the entire batch for all configured targets and expose the before and after previews, form edits, and Rust diff through both interfaces. Apply accepted proposals through the shared transaction API so edits are revision-checked, recoverable, and undoable.

Run hosted agents under a tested provider sandbox or OS-enforced isolation. Mediate reads for the chosen workspace and require authorization before command execution. Accept authorization through the IDE review UI or explicit CLI options and workspace policy. Keep hosted sessions in proposal mode with writes mediated by the shared transaction service. Verify containment for direct capabilities such as process launches and file access. [ACP security considerations](https://agentclientprotocol.com/protocol/v1/security)

## Implementation libraries

| Need | Proposed dependency or tool |
| --- | --- |
| Desktop IDE | Slint and `slint-build` for declarative UI, `rfd` for native file dialogs. [Slint](https://docs.slint.dev/latest/docs/rust/slint/) · [rfd](https://docs.rs/rfd/latest/rfd/) |
| Widgetsets | `windows` and `embed-resource` for Win32. `cxx`, CMake, and Qt 6 Widgets for Qt. `gtk4` and `gio` for GTK. `objc2-app-kit` for AppKit. Pin and test each SDK independently. |
| CLI, forms, and stable IDs | `clap`, `serde`, `serde_json`, `schemars`, `uuid`, and `thiserror`. [clap](https://docs.rs/clap/latest/clap/) · [Serde](https://serde.rs/) · [schemars](https://docs.rs/schemars/) · [uuid](https://docs.rs/uuid/) · [thiserror](https://docs.rs/thiserror/) |
| Workspace, processes, and diagnostics | `cargo_metadata` for Cargo's formats, `tokio` for asynchronous child processes and I/O, and `tracing` for local diagnostics. Add `notify` when external edits need live refresh and test file replacement events on Windows. [cargo_metadata](https://docs.rs/cargo_metadata/) · [Tokio](https://docs.rs/tokio/) · [tracing](https://docs.rs/tracing/) · [notify](https://docs.rs/notify/) |
| Review and handoff | `similar` for line diffs, the system Git client for user-requested Git operations, and a configurable external editor. [similar](https://docs.rs/similar/) |
| Testing | Rust's test harness for form commands and migration, `tempfile` for workspace fixtures, golden files for generated `.rc` and `.ui`, a headless adapter for event tests, and native smoke tests for each published target. [tempfile](https://docs.rs/tempfile/) |

[Project home](index.md) · [Requirements](requirements.md) · [Development roadmap](roadmap.md)

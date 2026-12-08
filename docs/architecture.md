---
title: RadRust technical plan
description: Form resources, Rust tooling, and agent integration for a visual desktop IDE.
---

# Technical plan

## Recommended starting point

Prove one Windows x64 form in a small standalone designer. Use Slint for the designer shell, preview, and exported form. Keep the form model and commands in a toolkit-independent Rust library so a shell decision can change without rewriting saved forms. Use an existing editor for Rust in the first prototype. Integrate the editor only once opening a form, handling an event, and running the app work reliably.

The first audience is Rust developers building desktop utilities, settings panels, and small internal tools. Windows is the initial validation platform. The form model should keep paths and layout rules portable so Linux and macOS can be tested after the first milestone.

## Toolkit selection

| Candidate | Best fit | Trade-off for RadRust |
| --- | --- | --- |
| **Slint** | Initial shell and form target. `.slint` files define layouts, typed properties, and callbacks. The interpreter can render source from memory and return diagnostics. | Verify canvas embedding and selection coordinates on Windows. Establish the distribution terms for the IDE and exported apps separately. [Slint tooling](https://docs.slint.dev/latest/docs/slint/) · [Interpreter API](https://docs.slint.dev/latest/docs/rust/slint_interpreter/struct.Compiler) · [License options](https://github.com/slint-ui/slint#license) |
| **Qt Quick and CXX-Qt** | Alternative form target if the project needs the Qt ecosystem. QML provides declarative resources and CXX-Qt exposes Rust logic as Qt objects. | Qt, a C++ toolchain, and CMake add setup and packaging work. Check licenses for the actual Qt modules selected. [CXX-Qt setup](https://kdab.github.io/cxx-qt/book/getting-started/index.html) · [Qt licensing](https://www.qt.io/licensing/) |
| **GTK 4 and gtk4-rs** | Alternative when GTK and Linux desktop support become a priority. GtkBuilder XML and Blueprint are declarative, and Cambalache already provides visual editing. | Validate Windows installation, packaging, and accessibility with an actual release build before choosing it. [GTK templates](https://gtk-rs.org/gtk4-rs/stable/latest/book/composite_templates.html) · [Cambalache](https://blogs.gnome.org/gtk/2026/03/20/cambalaches-first-major-milestone/) |
| **Tauri 2 and Monaco** | Alternative standalone shell if an integrated text editor becomes a priority. Templates can define the shell, while Rust owns project state and commands. | Adds a web frontend and an IPC boundary. Verify WebView2 integration, keyboard behavior, and how the Slint preview fits before switching. [Tauri process model](https://v2.tauri.app/concept/process-model/) · [Monaco](https://github.com/microsoft/monaco-editor) |
| **VS Code custom editor** | A lighter distribution route if the prototype benefits from VS Code's editing and language tooling. The same Rust core can be driven by a thin extension. | The host owns the workspace and UI integration. Ruxel Studio already explores this workflow. [Custom Editor API](https://code.visualstudio.com/api/extension-guides/custom-editors) · [Ruxel Studio](https://github.com/c0mbit/ruxel-studio) |
| **Iced and egui** | Viable code-first Rust GUI libraries. They can support a separate designer resource and a generator if demand calls for these targets. | Their usual authoring models would require RadRust to define more of the form-to-widget contract. [Iced](https://github.com/iced-rs/iced) · [egui](https://github.com/emilk/egui) |
| **WinUI / windows-rs** | Candidate if Windows-only system integration becomes the top requirement. WinUI uses XAML, and `windows-rs` exposes Windows APIs. | Microsoft's documented WinUI workflow targets C# and C++. Validate Rust integration, XAML tooling, and deployment before committing. [WinUI](https://learn.microsoft.com/en-us/windows/apps/winui/) · [windows-rs](https://github.com/microsoft/windows-rs) |

Slint already offers drag-and-drop design mode and has announced a Visual Editor and an AI plugin. Ruxel Studio covers visual design inside VS Code, and Ruststudio covers broader Rust IDE workflows. Compare those tools on a single task before building a canvas from scratch. Time the flow from a blank Cargo project to a tested Rust event handler with a reviewed UI change. Reuse an existing designer if it exposes a suitable integration and its license fits. RadRust's proposed focus is the full form-to-Rust event workflow with structured, reviewable agent edits. [Slint design mode](https://slint.dev/blog/slint-1.6-released) · [Slint AI plugin](https://www.slint.dev/blog/slint-ai-plugin) · [Ruxel Studio](https://github.com/c0mbit/ruxel-studio) · [Ruststudio user guide](https://ruststudio.org/docs)

## Forms, layout, and history

Store each designer-managed form in one versioned `.radform.json` file. Give the form and each node a stable ID that survives moves and renames. A node records its widget type, name, typed properties, children where supported, layout values, and event bindings. The initial vocabulary is a window, row, column, label, text input, button, and checkbox. Expose a small set of typed properties for each widget through a shared registry. Use the same registry for the palette, inspector, validation, and generation.

Start with row and column layouts, padding, alignment, spacing, and sizing policies. Dragging into a layout reorders or reparents nodes. Show the insertion point before committing. Provide keyboard equivalents through the object tree. Reserve a property row for controls and labels that are visible. Hide inapplicable rows, and collapse panels when they have no content so unused labels leave no gaps. Check resize behavior, longer text, keyboard focus order, and 100%, 150%, and 200% Windows display scaling.

Represent user edits as typed commands such as insert widget, move widget, set property, and bind event. Validate parent and child relationships, IDs, value types, references, and event signatures before applying a transaction. Group a drag or a batch of approved agent operations as one undo step. Save stable, human-readable JSON using fixed key and property ordering while preserving child order. Save using a same-directory atomic replacement strategy tested on Windows. Detect external changes before overwriting a file and offer reload or review if the in-memory revision is stale. Reject unsupported schema versions with a clear message and add explicit migrations as the schema evolves.

## Generation, preview, and Rust events

Generate a readable `.slint` form from the same model for preview and export. Keep the hand-written event handlers and application state in Rust-owned files. A checked-in generated resource is a derivative of the form, and generation should be deterministic. Track the generated file's expected content to detect manual edits and present a conflict before overwriting. Applications can refer to hand-authored Slint components through documented boundaries once custom components are supported. Editing an existing arbitrary `.slint` file visually is outside the first release.

Use the stable interpreter API for the designer preview and `slint-build` for exported Cargo projects. Render design-time sample values without compiling the user's app or invoking its event handlers. Keep the last valid preview visible when the current changes fail to compile. Surface diagnostics and map generated source locations to form nodes. Draw selection and drop markers in the designer layer, and validate their coordinates under resize and DPI scaling. If embedded native rendering fails the prototype, validate with Slint Viewer or a separate preview process while keeping the canvas and runtime renderer on the same form model. [Interpreter API](https://docs.slint.dev/latest/docs/rust/slint_interpreter/) · [Slint build integration](https://docs.slint.dev/latest/docs/rust/slint_build/)

Expose a Slint callback for the button's click. Bind it to a stable, named handler in the application-owned Rust module through generated glue. The Events inspector should open an existing handler in the editor or offer to append a new stub through a reviewable patch. Renaming a widget must preserve its binding. A missing handler or incompatible signature should be reported through validation or Cargo diagnostics. The reference app stores the text in Rust and updates a status label on click.

## Cargo and editor integration

- Discover workspace members and executable targets with `cargo metadata`. Run `cargo check` and `cargo run` for the selected package and target. Parse JSON diagnostics where supported and resolve spans relative to the workspace. Stream process output without blocking UI work, show exit status, and support cancellation. [Cargo metadata](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html) · [Cargo external tools](https://doc.rust-lang.org/cargo/reference/external-tools.html)
- Open Rust files and diagnostics in an existing editor for the first release. If an integrated editor is warranted, use `rust-analyzer` over LSP for completion, definition navigation, and diagnostics. Add breakpoints, variables, and stepping later through DAP and a verified adapter such as `lldb-dap`, with a Windows smoke test before committing to it. [rust-analyzer](https://rust-analyzer.github.io/book/) · [Debug Adapter Protocol](https://microsoft.github.io/debug-adapter-protocol/) · [LLDB DAP](https://lldb.llvm.org/use/lldbdap.html)
- Export a standard Cargo application that builds after closing the IDE. Its runtime dependency is the selected UI toolkit. All RadRust-specific editing and agent logic belongs in the IDE.

## AI agent integration

Use the official Rust SDK for Agent Client Protocol (ACP). Start with ACP v1 over stdio, a fake agent for tests, and one user-configured real agent such as Codex through `codex-acp`. ACP connects the IDE to the agent. Model Context Protocol (MCP) can later expose RadRust form tools to compatible agents. Test the value of the integration before adding a second adapter or a direct Codex App Server integration. [ACP protocol](https://agentclientprotocol.com/protocol/v1/overview) · [ACP Rust SDK](https://github.com/agentclientprotocol/rust-sdk) · [Codex ACP adapter](https://github.com/zed-industries/codex-acp) · [MCP architecture](https://modelcontextprotocol.io/specification/latest/architecture)

The user explicitly starts a session and sees what workspace and form context will be shared. Start with the selected form and node IDs, available properties and events, relevant Rust handler files, and recent build diagnostics. Credentials stay with the agent or its credential store. Surface the chosen provider and any remote data use before sending workspace content.

Ask for a proposed batch of typed form commands accompanied by any Rust diff. The first implementation can validate a structured proposal from the agent response. A later MCP tool can submit the same proposal directly. Run form changes through the same validation and undo history as canvas edits. Show before and after previews, plus readable Rust and form diffs. Apply the accepted batch only against the reviewed workspace revision. If the files change during review, refresh the diff and validate again. Stage multi-file changes with backups and restore or report recovery if writes fail partway through.

Run the pilot agent under a tested provider sandbox or OS-enforced isolation. Only enable mediated reads for the chosen workspace and require an explicit choice before command execution. Keep the session in proposal mode with direct workspace writes disabled. An ACP permission prompt covers requests that pass through the client. Verify containment for any capability the agent process could exercise directly, including process launches and file access. If containment is unavailable on the target machine, keep the agent session disabled there until it passes the security checks. [ACP security considerations](https://agentclientprotocol.com/protocol/v1/security)

## Libraries to start with

| Need | Proposed dependency or tool |
| --- | --- |
| Declarative UI, preview, export | `slint`, `slint_interpreter`, `slint-build`. Prototype with compatible pinned versions and confirm upgrade behavior. [Slint Rust docs](https://docs.slint.dev/latest/docs/rust/slint/) |
| Forms and stable IDs | `serde`, `serde_json`, `uuid`, and `thiserror`. Add `schemars` when exposing the form or action schema to agents or external tools. [Serde](https://serde.rs/) · [uuid](https://docs.rs/uuid/) · [thiserror](https://docs.rs/thiserror/) · [schemars](https://docs.rs/schemars/) |
| Workspace, processes, and diagnostics | `cargo_metadata` for Cargo's formats, `tokio` for asynchronous child processes and I/O, and `tracing` for local diagnostics. Add `notify` when external edits need live refresh and test file replacement events on Windows. [cargo_metadata](https://docs.rs/cargo_metadata/) · [Tokio](https://docs.rs/tokio/) · [tracing](https://docs.rs/tracing/) · [notify](https://docs.rs/notify/) |
| Review and handoff | `similar` for line diffs, the system Git client for user-requested Git operations, and a configurable external editor. [similar](https://docs.rs/similar/) |
| Testing | Rust's test harness for form commands and migration, `tempfile` for workspace fixtures, snapshots for generated Slint, and Windows smoke tests for preview, scaling, and Cargo export. [tempfile](https://docs.rs/tempfile/) |

[Project home](index.md) · [Development roadmap](roadmap.md)

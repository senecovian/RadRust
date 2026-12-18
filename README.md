# RadRust

**A Lazarus-style RAD IDE, native widgetset library, and complete CLI for Rust desktop apps.**

> [!WARNING]
> RadRust is an experimental proof of concept exploring the idea of an Agentic RAD IDE, where developers and AI agents can work together within a traditional visual RAD environment.
>
> This project is intended for experimentation only. It is not production-ready, and its architecture, features, APIs, and project formats may change or be abandoned entirely. Do not use it for production applications.

RadRust is designed to cover the full desktop development workflow. Design forms, wire their events to Rust, edit and debug the application, and build packages for the selected widgetsets. The same form and Rust handlers work with the shared control API. The required desktop targets are Win32 and Qt Widgets on Windows, GTK 4 and Qt Widgets on Linux, and AppKit and Qt Widgets on macOS.

**Status:** In development. The Slint desktop IDE includes a project explorer, component palette, form canvas, inspector, and proposal review. The standalone CLI shares the same project files and form commands. A separate Windows designer provides a native Win32 preview.

## W.I.P. Screenshot

![RadRust IDE with a form open in the designer](docs/ide-wip.png)

## Try the desktop IDE

The Slint IDE targets Windows, Linux, and macOS. Build with Rust 1.95 or newer. Windows needs the MSVC build tools. Linux needs a supported X11 or Wayland desktop, Fontconfig development files and `pkg-config` to build, and a desktop portal or Zenity for native file dialogs. macOS uses the platform's desktop and developer tools.

Open the included demo in the IDE:

```text
cargo run --locked -p radrust-ide -- examples/support-request.radform.json
```

Use **Open proposal** and select `examples/support-request.proposal.json`. **Current** and **Proposed** switch the form canvas and the **Review** inspector lists the affected items. In **Proposed**, pick a control from the palette to place it, drag existing controls, resize them with the selection handle, or edit properties and event bindings. The original form stays on disk until **Accept**. Use **Reject** to discard the proposal and any edits made during review.

The **Form JSON** tab shows the resource shared by the GUI and CLI. **Export Win32** writes a native `.rc` resource. The Slint canvas displays portable previews. For actual Windows controls and interactive input testing, use the Win32 designer below. Open a copy of the demo form if you want to keep a clean demo for future runs.

## Try the native Win32 designer

Build on Windows with Rust, the MSVC C++ build tools, and the Windows SDK installed. Open a copy of the bundled form from PowerShell.

```powershell
$demo = Join-Path ([System.IO.Path]::GetTempPath()) "$([guid]::NewGuid()).radform.json"
Copy-Item examples/support-request.radform.json $demo
cargo run --locked -p radrust-designer -- $demo
```

Use the buttons below the form selector to create a form, edit its title and dimensions, or delete it. Choose a control from the palette, press **Place**, then click the canvas. Drag a control to move it. Select it and drag its lower-right handle to resize it. The inspector lets you set exact bounds, text, and handler names. **Test controls** switches the canvas to native interaction with temporary input.

Use **Open proposal** to load `examples/support-request.proposal.json`. **Current** and **Proposed** switch the canvas between versions, and the control list marks additions, changes, and removals. Use the same canvas and inspector tools to revise the **Proposed** form before accepting. **Accept** saves your edits with the proposal. **Reject** discards the review. Outside review, manual edits save directly to the project file.

This build supports labels, text inputs, buttons, and checkboxes with absolute bounds. The inspector can edit controls beyond the visible canvas. Handler names are stored as metadata. The complete requirements below also cover responsive layout, additional widgetsets, and the Cargo editor, build, and debug workflows.

## Use the CLI with an agent

```powershell
cargo run --locked -p radrust-cli -- schema
cargo run --locked -p radrust-cli -- inspect examples/support-request.radform.json
cargo run --locked -p radrust-cli -- review examples/support-request.radform.json --proposal examples/support-request.proposal.json
```

Give an agent the schema and the result of `inspect`. Ask it to write a JSON proposal with the returned revision and a description of its changes. Review the proposal in the designer or with `review`, which returns before and after snapshots. Apply an approved proposal with `apply` using the same arguments. Both commands accept `--proposal -` for standard input. Use `init` to create a project and `export-win32` to get its native `.rc` resource. Run `radrust --help` for arguments and options.

Successful commands return versioned JSON on standard output. Execution errors return versioned JSON on standard error. Exit codes are `0` for success, `1` for an execution error, `2` for invalid command usage, and `3` for a stale proposal. Keep a proposal with the project revision it describes and regenerate it after a conflict.

## Product requirements

| Area | Required capability |
| --- | --- |
| Visual design | Multiple forms, component palette, layout canvas, object tree, property and event inspectors, reusable controls, assets, native previews, undo, and redo |
| Portable and native controls | A stable common form, layout, and event API, with toolkit-specific resources, capability checks, and explicit widgetset extensions |
| Rust development | Integrated Rust editor and debugger, Cargo workspace and target management, diagnostics, check, build, run, test, export, and packaging |
| Full CLI | Every project operation is available to humans, AI agents, and CI from a standalone terminal interface with non-interactive commands, versioned JSON, and documented exit codes |
| Agent integration | Any terminal-capable agent can use the CLI. The IDE also supports configured ACP agents with form context and reviewable changes |

Read the [requirements](docs/requirements.md) for CLI parity and release scope, the [technical plan](docs/architecture.md) for implementation choices, and the [roadmap](docs/roadmap.md) for delivery and verification.

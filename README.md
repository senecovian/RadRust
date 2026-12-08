# RadRust

**A Lazarus-style RAD IDE, native widgetset library, and complete CLI for Rust desktop apps.**

RadRust is designed to cover the full desktop development workflow. Design forms, wire their events to Rust, edit and debug the application, and build packages for the selected widgetsets. The same form and Rust handlers work with the shared control API. The required desktop targets are Win32 and Qt Widgets on Windows, GTK 4 and Qt Widgets on Linux, and AppKit and Qt Widgets on macOS.

**Status:** In development. The working build includes a resource-based Windows designer, native control previews, and a standalone CLI for inspecting forms, reviewing and applying proposals, and exporting Win32 resources.

## Try the designer

Build on Windows with Rust, the MSVC C++ build tools, and the Windows SDK installed. Open a copy of the bundled form from PowerShell.

```powershell
$demo = Join-Path ([System.IO.Path]::GetTempPath()) "$([guid]::NewGuid()).radform.json"
Copy-Item examples/support-request.radform.json $demo
cargo run --locked -p radrust-designer -- $demo
```

Use **Open proposal** to load `examples/support-request.proposal.json`. **Current** and **Proposed** switch the native preview, and the control list marks additions, changes, and removals. Click a control in the preview or select it in the list to inspect its text, bounds, and handler binding. Use **Update**, **Add**, and **Remove** in the **Proposed** view to revise the agent's work before saving. **Accept** saves the edited proposal. **Reject** discards the entire review. Outside review, manual edits save directly to the project file.

The current form editor supports labels, inputs, buttons, and checkboxes at fixed positions. Handler names are stored as metadata. The complete requirements below also cover responsive layout, additional widgetsets, and the Cargo editor, build, and debug workflows.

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

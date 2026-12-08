# RadRust

**A Lazarus-style RAD IDE, native widgetset library, and complete CLI for Rust desktop apps.**

RadRust is designed to cover the full desktop development workflow. Design forms, wire their events to Rust, edit and debug the application, and build packages for the selected widgetsets. The same form and Rust handlers work with the shared control API. The required desktop targets are Win32 and Qt Widgets on Windows, GTK 4 and Qt Widgets on Linux, and AppKit and Qt Widgets on macOS.

**Status:** Requirements and design. This repository documents the complete implementation required for release.

## Product requirements

| Area | Required capability |
| --- | --- |
| Visual design | Multiple forms, component palette, layout canvas, object tree, property and event inspectors, reusable controls, assets, native previews, undo, and redo |
| Portable and native controls | A stable common form, layout, and event API, with toolkit-specific resources, capability checks, and explicit widgetset extensions |
| Rust development | Integrated Rust editor and debugger, Cargo workspace and target management, diagnostics, check, build, run, test, export, and packaging |
| Full CLI | Every project operation is available to humans, AI agents, and CI from a standalone terminal interface with non-interactive commands, versioned JSON, and documented exit codes |
| Agent integration | Any terminal-capable agent can use the CLI. The IDE also supports configured ACP agents with form context and reviewable changes |

Read the [requirements](docs/requirements.md) for CLI parity and release scope, the [technical plan](docs/architecture.md) for implementation choices, and the [roadmap](docs/roadmap.md) for delivery and verification.

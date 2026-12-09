---
title: RadRust product requirements
description: The form designer, portable controls, and the development workflow
---

## Design and build a desktop application

- Create and open normal Cargo workspaces. A **New Rust Desktop App** template asks for target platforms and widgetsets, sets up missing prerequisites, and opens an editable first form.
- Design multiple forms and dialogs with a palette, canvas, object tree, properties and events inspector, and undo and redo. Provide reusable components, local assets, tab order, label associations, and keyboard editing. Use declarative resources wherever the toolkit offers them. In the designer, collapse inapplicable labels with their fields and give available space to the content.
- Place widgets in rows, columns, and grids using alignment, minimum size, spacing, padding, and expansion. Use the toolkit's font metrics and measure content so layouts handle resizing, high DPI, and longer translated text.
- Bind events to typed application-owned Rust handlers. Moving a control or renaming its display name keeps the binding. Generating toolkit resources keeps handwritten handlers, assets, and manual resources available across builds.
- Preview the selected widgetset using its real controls and sample data. Support alternative viewport sizes and input testing. The preview process receives form data and sample values. The build or run workflow launches the full application with its Rust handlers.
- Host the designer in RustRover on Windows, Linux, and macOS. Use its Rust editor, Cargo integration, and native debugger. Package apps on qualified Windows, Linux, and macOS build hosts using the selected toolkit's tooling.

## Shared coverage and toolkit capabilities

The portable profile is a versioned set of controls and behavior supported by the required widgetsets. It guarantees compatible events and layout intent across targets. Each toolkit determines control appearance and platform conventions. The first cross-platform release requires Win32 on Windows, GTK 4 on Linux, AppKit on macOS, and Qt 6 Widgets on all three. See the [widgetset plan](widgetsets.md) for mappings and qualification criteria for other mainstream frameworks.

The designer shows fields and controls available to every selected target. A developer can enable toolkit-specific components or properties in a target scope. A target that needs different behavior can declare an alternative or an intentional omission. Before generation, report incompatible controls and properties with the form location and the affected target. Preserve toolkit-specific data when an editor or agent changes a shared property.

## Command line and agent access

The CLI must work independently of RustRover and its license. It must expose every RadRust project operation, with headless validation and generation and a native runner where preview or UI tests need one. Designer operations and CLI commands use one implementation for schema validation, editing transactions, previews, and resource generation.

| Workflow | Required operations |
| --- | --- |
| Projects and setup | Scaffold, inspect, configure targets, report missing SDKs, and export a buildable Cargo project. |
| Forms and components | List, add, edit, move, remove, and bind controls using stable IDs. Discover control and property schemas and selected-target capabilities. |
| Review and history | Validate batches, return a dry-run diff, apply against the reviewed revision, detect conflicts, and undo or redo edits. |
| Preview and build | Validate and generate resources, request a toolkit preview and screenshot, and invoke build, test, and package on the selected runner. |

Provide human-readable help, versioned JSON input and output, stable exit codes, and progress and cancellation for long-running work. Agents can use the CLI from any host that supports terminal tools. For an edit, the agent inspects the workspace, proposes a batch, and returns a diff and target diagnostics for review. The designer lets a developer compare the current and proposed form, inspect the source diff, apply or dismiss the proposal, and refine the result visually. The approved batch applies as one undoable change.

## Release completion

A developer can create, preview, build, debug, and package a multi-form application from one form source and one set of Rust handlers on the required widgetsets. CI verifies the same RadRust project operations through the CLI and runs the packaged applications without an IDE. Publish a tested matrix naming the OS, CPU architecture, SDK versions, controls, and supported preview, build, and packaging capabilities for each combination.

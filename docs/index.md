---
title: RadRust
description: Visual RAD for cross-platform Rust desktop apps
---

RadRust is a Delphi-style visual RAD project for RustRover. Design forms and inspect their controls and event bindings alongside Rust source. The project follows Lazarus's widgetset model for building native Windows, Linux, and macOS apps from the same form files.

## One form, real toolkit controls

The shared form covers windows, dialogs, labels, buttons, inputs, selection controls, and responsive layouts. The selected widgetset supplies the controls, so fonts, focus, keyboard behavior, and appearance follow that toolkit. Use Win32 on Windows, GTK 4 on Linux, and AppKit on macOS, or choose Qt 6 Widgets for all three systems. The designer checks portability against the targets you select and offers toolkit-specific features when available.

For example, design a preferences dialog with a text field, a checkbox, and a Save button. The same form file and Rust Save handler drive a Win32 dialog resource, a GTK Builder form, an AppKit interface resource, and a Qt Designer form. Preview each version with its toolkit and check how it behaves as the window resizes.

## From a new form to a running app

The complete workflow starts with a **New Rust Desktop App** template that guides setup for Rust and the selected widgetsets. Develop and debug in RustRover and use compatible runners to build, preview, and package for each target. Generated projects use Cargo and the toolkit's usual build tools.

The Design view lets developers add forms, place and move controls, edit properties, and review agent changes. Agents use the standalone command line to discover the schema, inspect a form revision, and submit typed edits. Developers can compare the current and proposed form visually and inspect the JSON diff.

The repository includes a RustRover plugin build, a CLI, and Win32 dialog resource export. Read the [product requirements](requirements.md), [technical design](architecture.md), [widgetset plan](widgetsets.md), and [release roadmap](roadmap.md).

---
title: RadRust
description: Visual RAD for cross-platform Rust desktop apps
---

RadRust is a planned Visual Studio 2026 extension for building native Rust desktop applications in the style of Lazarus. Use a component palette, form canvas, object tree, and properties and events inspector. Arrange controls visually, bind them to Rust handlers, and build the same application for Windows, Linux, and macOS.

## One form, real toolkit controls

The shared form covers windows, dialogs, labels, buttons, inputs, selection controls, and responsive layouts. The selected widgetset supplies the controls, so fonts, focus, keyboard behavior, and appearance follow that toolkit. Use Win32 on Windows, GTK 4 on Linux, and AppKit on macOS, or choose Qt 6 Widgets for all three systems. The designer checks portability against the targets you select and offers toolkit-specific features when available.

For example, design a preferences dialog with a text field, a checkbox, and a Save button. The same form file and Rust Save handler drive a Win32 dialog resource, a GTK Builder form, an AppKit interface resource, and a Qt Designer form. Preview each version with its toolkit and check how it behaves as the window resizes.

## From a new form to a running app

Choose **New Rust Desktop App**, select target profiles, and let RadRust set up missing upstream Rust and toolkit dependencies. Design and debug on Windows inside Visual Studio. Build, preview, and package Linux and macOS targets on compatible runners. The exported projects use Cargo and the selected toolkit's usual build tools.

Form changes are text diffs. The same command-line operations used in CI let AI agents inspect a form, propose edits, and validate them before a developer applies the diff.

RadRust is in planning. Read the [product requirements](requirements.md), [technical plan](architecture.md), [widgetset plan](widgetsets.md), and [release roadmap](roadmap.md).

---
title: RadRust
description: Design Rust desktop forms once and build them with Win32, Qt Widgets, or other native widgetsets.
---

# A visual RAD IDE for Rust

RadRust brings the Lazarus form designer and widgetset model to Rust desktop development. Arrange controls on a canvas, set properties in an inspector, and wire events to Rust functions. Choose a widgetset at build time. The planned portable controls work through the same form and event API, whether the app runs with Win32 controls or Qt Widgets. AI assistance is optional and proposes changes you can inspect before applying.

## The first milestone

Build a small Windows desktop app with a text field, button, and status line. Drag the controls into a resizable layout, preview each widgetset, and connect the button to a single Rust handler. Build the project separately for Win32 and Qt 6 Widgets. Then ask an agent to add validation and review the form and code changes together.

RadRust is in the planning stage. Qt 6 Widgets is the proposed shared toolkit across Windows, Linux, and macOS. GTK 4 on Linux and AppKit on macOS are planned additional widgetsets. Exported apps will use standard Cargo workspaces and toolkit-specific UI resources where supported.

- [Technical plan](architecture.md) covers the UI toolkits, form format, rendering, Cargo integration, and agent protocol.
- [Development roadmap](roadmap.md) describes the prototype, first release gates, and decisions to validate.
- [GitHub repository](https://github.com/senecovian/RadRust) contains the project documentation.

---
title: RadRust
description: Design desktop forms visually, wire events in Rust, and review AI-assisted changes.
---

# A visual RAD IDE for Rust

RadRust brings the form workflow of Delphi, Lazarus, WinForms, and WPF to Rust desktop development. Arrange widgets on a canvas, set properties in an inspector, wire events to Rust functions, and run the app with Cargo. AI assistance is optional and proposes changes you can inspect before applying.

## The first milestone

Build a small Windows desktop app with a text field, button, and status line. Drag the controls into a resizable layout, preview the window, and connect the button to a Rust handler. Then ask an agent to add validation and review the form and code changes together.

RadRust is in the planning stage. The first implementation will test Slint as the form toolkit and use a separate, versioned form file to drive the designer. Exported apps will have normal Cargo projects and readable declarative UI files.

- [Technical plan](architecture.md) covers the UI toolkits, form format, rendering, Cargo integration, and agent protocol.
- [Development roadmap](roadmap.md) describes the prototype, first release gates, and decisions to validate.
- [GitHub repository](https://github.com/senecovian/RadRust) contains the project documentation.

---
title: RadRust
description: A visual Rust desktop IDE with native widgetsets and a complete CLI for developers, AI agents, and CI.
---

# A visual RAD IDE and CLI for Rust

RadRust brings the Lazarus form designer and widgetset model to Rust desktop development. The required product covers visual design, Rust editing and debugging, native preview, testing, and packaging. Applications can use a portable control API with Win32, GTK 4, or AppKit, or select Qt Widgets as a shared toolkit across Windows, Linux, and macOS.

## Full CLI access

Every project operation must also work from the command line. An AI agent or CI job must be able to create a project, inspect and edit its form tree, wire Rust handlers, preview and validate the changes, and build, debug, test, and package the application without opening the IDE. The CLI will provide versioned JSON, discoverable schemas, and batch edits with review and rollback.

RadRust is in development. The Slint IDE, Windows native designer, and standalone CLI share typed form edits and a proposal review workflow. Release acceptance requires working implementations of the complete visual IDE, CLI, controls library, declared widgetsets, and agent integration. [Try the development build](https://github.com/senecovian/RadRust#try-the-desktop-ide)

- [Requirements](requirements.md) define the complete product and CLI contract.
- [Technical plan](architecture.md) covers widgetsets, form resources, rendering, Rust tooling, and agent integration.
- [Development roadmap](roadmap.md) describes the work and release acceptance criteria.
- [GitHub repository](https://github.com/senecovian/RadRust) contains the project documentation.

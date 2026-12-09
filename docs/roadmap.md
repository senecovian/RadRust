---
title: RadRust release roadmap
description: Complete cross-platform visual RAD in RustRover and at the command line
---

RadRust is complete when a developer can design, build, debug, and package a multi-form app for every required widgetset, and when terminal users and AI agents can reproduce the project operations headlessly.

| Milestone | Build | Exit criterion |
| --- | --- | --- |
| RustRover designer | Use a Design view alongside JSON. Add a component palette, multi-form editing, direct manipulation, a typed property and events inspector, and undo. Open a validated proposal in the designer and compare the current and proposed form visually and as source. | A developer can design and revise a multi-form project and apply an agent proposal as one undoable edit. Equivalent CLI operations produce the same source. |
| Native widgetset boundary | Generate native Win32 and Qt Widgets forms from the same model, connect typed events to Rust, and use RustRover for Cargo build and debugging. Exercise GTK Builder and AppKit interface resources on their target hosts. | The same form and handler build with Win32 and Qt. Both use real toolkit controls and preserve focus order, label association, resizing, and event behavior. |
| Cross-platform coverage | Complete GTK 4 and AppKit and qualify Qt on Linux and macOS. Connect native preview and build runners. Add setup, diagnostics, local assets, packaging, and accessibility checks. | One workspace with identical form and handler files builds and packages for all six OS and widgetset combinations. On each host, the preview and packaged app pass the portable control tests. |
| Complete release | Verify the RustRover plugin on Windows, Linux, and macOS, publish it on JetBrains Marketplace, and publish the standalone CLI, generated templates, and tested support matrix. | Plugin releases pass compatibility verification. Clean installs can create and debug an app. CI completes the build and packaging workflow through the CLI. |

## Release checks

- Add forms and dialogs, arrange controls, bind an event, rename its control, undo and redo a batch, and reopen the saved file. Test an out-of-date proposal, interrupted write, outside edit, and unknown toolkit extension data.
- Verify resize behavior, high DPI and mixed scales where applicable, long translations, tab order, keyboard activation, screen-reader labels, and exactly-once handlers on each toolkit. Compare preview and built-app behavior for the same resource.
- Verify project setup on clean and preconfigured machines. Exercise pinned Rust toolchains, proxy and offline failures, paths with spaces and non-ASCII characters, and missing runners or SDKs. Set a breakpoint in a typed handler using RustRover on every qualified debugger host.
- Build from a clean checkout, launch the packaged app on a target machine, and verify deterministic CLI artifacts and actionable diagnostics. Compare an IDE edit with the same CLI edit and verify a reviewed batch can be rejected as stale.

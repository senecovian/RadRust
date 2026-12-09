---
title: RadRust release roadmap
description: From the first native form to a cross-platform extension
---

The first prototype proves the feature the rest of the product depends on. Design a native form inside Visual Studio, connect it to Rust, and reuse it with a second widgetset before freezing the shared model.

| Milestone | Build | Exit criterion |
| --- | --- | --- |
| 0. Prove the editor and native form | Create a VSIX in the Visual Studio experimental instance. Open a form document with design and source views. Generate a Win32 resource with a label, text input, and button. Wire the button to Rust and get rust-analyzer and native debug running. | Edit the form in Visual Studio, preview actual Windows controls, build with Cargo, and break in the button's Rust handler. |
| 1. Prove the widgetset boundary | Add a Qt Widgets adapter for the same demo and shared event API. Prototype GTK Builder and AppKit nib generation on native hosts while the schema is small. | The original form and handler build with Win32 and Qt Widgets. The Qt form uses real widgets and both targets preserve label association, tab order, and sizing. Linux and macOS resource probes identify required adapter differences before the schema is pinned. |
| 2. Ship a Windows RAD preview | Finish the palette, object tree, properties and events inspector, responsive layout, multiple forms, and undo. Add the **New Rust Desktop App** setup flow, Cargo commands, native debug, and the CLI for inspect, edit, validate, generate, and preview. | A developer on a clean Windows VM can set up Rust and a selected widgetset in Visual Studio, design a multi-form app, and debug it. The CLI reproduces the same project files and generated resources. |
| 3. Qualify cross-platform RAD | Finish GTK 4 and AppKit and qualify Qt Widgets on Linux and macOS. Connect native build and preview runners and add packaging for the tested targets. | One workspace with identical form and handler files builds and packages for all six OS and widgetset combinations. The previews and packaged applications pass the portable control tests on their target hosts. |
| 4. Release and expand | Publish the matrix, template and CLI reference, and VSIX on Visual Studio Marketplace. Qualify the next native toolkit and then add the declarative, drawn, and WebView adapters in the widgetset plan. | Supported profiles meet the same release checks. New adapters report capabilities explicitly and can be added without modifying existing forms. |

## Release checks

- **Designer.** Add a form and dialog, rearrange controls, bind an event, rename its control, undo and redo a batch, and reopen the saved file. Test an out-of-date proposal, interrupted write, outside edit, and unknown toolkit extension data.
- **Native behavior.** Verify that the same form works with each required toolkit. Check tab order, keyboard activation, screen-reader labels, resize behavior, long strings, high DPI and mixed scales where applicable, and exactly-once handlers. Compare preview and built-app behavior for the same resource.
- **Setup and tools.** Start with clean and preconfigured machines. Exercise pinned Rust toolchains, interrupted installs, proxy or offline failures, paths with spaces and non-ASCII characters, and missing runners or SDKs. Verify that seeded applications build and that Windows F5 stops in a typed handler.
- **Packaging and automation.** Build from a clean checkout outside Visual Studio, start the packaged app on a target machine, and verify that the CLI emits deterministic artifacts and actionable diagnostics. Compare an IDE edit with the same CLI edit and verify a reviewed agent batch can be rejected as stale.

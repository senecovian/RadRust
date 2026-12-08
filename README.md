# RadRust

**A Lazarus-style visual RAD IDE and native widgetset library for Rust desktop apps.**

Design a form once, connect its events to Rust functions, and build it with the widgetset you choose. Like Lazarus, RadRust will define a common set of desktop controls and map them to the selected toolkit. A Windows build can use Win32 controls or Qt Widgets. A cross-platform project can keep one form and event model and choose Qt across supported desktops or use each platform's widgetset as support lands.

**Status:** Project planning. The first proof will build the same form with Win32 and Qt 6 Widgets on Windows x64. Linux with Qt and GTK 4, and macOS with Qt and AppKit, are planned targets subject to build and runtime testing.

## The first app

1. Create a Cargo project from the desktop app template and open its first form.
2. Drag a text input and button into a layout. Edit their labels and spacing in the property inspector and preview the result at different window sizes.
3. Open the button's event in the Rust editor and write a handler. Run the same Cargo project with Win32 and Qt Widgets. A click updates a status message using the input value in both builds.
4. Ask a configured agent to add input validation. Review the proposed form and Rust changes, apply them together, and run the test again.

## What we plan to build

| Area | First milestone |
| --- | --- |
| Visual forms | Component palette, layout canvas, object tree, property and event inspector, undo and redo |
| Portable controls | A shared form format and typed control, layout, and event API for the controls both widgetsets support |
| Native widgetsets | Win32 resource scripts and Qt Widgets `.ui` files generated from the same form, with room for toolkit-specific extensions |
| Rust tooling | Cargo workspace detection, widgetset selection, check and run controls, clickable diagnostics, and handoff to an existing editor |
| Agent integration | One opt-in Agent Client Protocol session with form context, reviewable changes, and explicit approval for command execution |

The [technical plan](docs/architecture.md) describes the portable API, resource formats, toolkit bindings, and preview strategy. The [roadmap](docs/roadmap.md) defines when a widgetset can be called supported.

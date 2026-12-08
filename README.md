# RadRust

**A visual rapid application development (RAD) IDE for Rust desktop apps.**

RadRust is inspired by the form-building workflow of Delphi, Lazarus, and the WinForms and WPF designers. Build a window on a canvas, edit its properties, connect events to Rust functions, and run it with Cargo. An optional AI agent works with the same forms and source files and presents changes for review.

**Status:** Project planning. The first prototype will target Windows x64, with Linux and macOS considered after the workflow is proven.

## The first app

1. Create a Cargo project from the desktop app template and open its first form.
2. Drag a text input and button into a layout. Edit their labels and spacing in the property inspector and preview the result at different window sizes.
3. Open the button's event in the Rust editor, write a handler, and run the app. A click updates a status message using the input value.
4. Ask a configured agent to add input validation. Review the proposed form and Rust changes, apply them together, and run the test again.

## What we plan to build

| Area | First milestone |
| --- | --- |
| Visual forms | Component palette, layout canvas, object tree, property and event inspector, undo and redo |
| GUI resources | Versioned form files, readable generated Slint markup, and application logic in ordinary Rust modules |
| Rust tooling | Cargo workspace detection, check and run controls, clickable diagnostics, and handoff to an existing editor |
| Agent integration | One opt-in Agent Client Protocol session with form context, reviewable changes, and explicit approval for command execution |

The recommended starting point is Slint for app forms and preview, a small Rust core for form editing and generation, and Cargo for building and running projects. Deliberate layout spacing and compact property rows keep the canvas and inspector usable. See the [technical plan](docs/architecture.md) for framework comparisons and the [roadmap](docs/roadmap.md) for implementation order and acceptance criteria.

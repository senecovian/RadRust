---
title: RadRust technical design
description: RustRover designer, shared Rust form engine, and native widgetsets
---

RadRust follows the Lazarus Component Library model. The designer works with a shared form structure and control API. The selected widgetset determines how controls are created, laid out, and connected to events. The same source can build with a different widgetset by selecting another target profile. [Lazarus widgetsets](https://lazarus-ccr.sourceforge.io/docs/lcl/lclplatformdef/lclplatformdirnames.html)

## Components

| Layer | Responsibility |
| --- | --- |
| RustRover | Supplies the project view, Rust editor, navigation, refactoring, Cargo commands, debugger, Git diff, and settings. RadRust installs into the user's copy of RustRover as an IntelliJ Platform plugin. |
| RadRust plugin | Register an editor for `.radform.json` in `plugin.xml`, with Design and standard text editing views for the same document. Use JetBrains controls and theme defaults, form files as declarative resources, and standard sizing and spacing. Use IDE document commands for undoable edits and the built-in diff viewer for proposal review. Add palette and build diagnostics tool windows where they need to coexist with the editor. |
| Shared Rust form engine and CLI | Use Serde, serde_json, and Schemars for versioned project and proposal formats. Own validation, layout intent, migrations, diagnostics, edit transactions, and resource generation. Expose machine-readable operations through the same CLI for the plugin, agents, and CI. |
| Application controls library | Expose typed control IDs, events, and operations such as reading an input, updating a label, and opening another form. Keep toolkit handles, FFI, thread affinity, and event loops within adapters. |
| Widgetset adapters | Supply a capability manifest, toolkit resource generation, runtime controls, and a preview helper. A target profile selects the adapter, build host, and packaging toolchain. |

The plugin uses Java and the public IntelliJ Platform SDK. The repository builds the ZIP against an installed RustRover 2026.3 distribution with JDK 25. For the release pipeline, use the IntelliJ Platform Gradle Plugin with the RustRover product target and Plugin Verifier for supported builds. [RustRover Gradle target](https://plugins.jetbrains.com/docs/intellij/tools-intellij-platform-gradle-plugin-dependencies-extension.html) · [IntelliJ tool windows](https://plugins.jetbrains.com/docs/intellij/tool-windows.html) · [Serde](https://serde.rs/)

## Form files and typed events

The current format stores a project and its forms in a version-one `.radform.json` resource using dialog units. The cross-platform format will store individual form resources and a project manifest for target profiles. Each form contains stable IDs, typed properties, a layout tree, child order, asset references, and event bindings. Version that format explicitly and migrate existing documents. Store toolkit extensions under their own namespaces, and preserve those values when a shared property changes.

Derive the shared palette and inspector fields from the selected target capabilities. A versioned portable profile supplies the baseline. Validate namespaced properties and target-specific alternatives against each configured target. Report diagnostics at the form and control, naming the affected target and available alternatives.

Generate bindings from stable IDs and typed events such as activation, text change, checked change, and selection change. The inspector can link to an existing Rust handler or create a stub in an application-owned source file. Normalize event meaning across toolkits and distinguish user changes from an application setting a value. Keep generated bindings and toolkit resources separate from handwritten files. Detect conflicts before replacing manually edited generated output.

## Document edits and agent reviews

The editor passes the current document text and the optional proposal text to `radrust evaluate` over standard input as `project_source` and `proposal_source`. The engine validates both and returns either the canonical project and revision or the validated before and after models. The plugin displays the proposed model alongside the ability to compare it with the original on the design surface or in a source diff. Applying a change checks the document stamp and uses one IDE undo command. Pending reviews are invalidated when the source document changes.

From a terminal, `radrust review` performs the same revision and typed-action checks against a saved form. `radrust apply` locks and atomically replaces the project file. The plugin stages edits in the IDE document and persists them through the IDE's normal save lifecycle, so use the saved revision when preparing a proposal from disk. For multi-file changes, add recoverable journaling and explicit migrations before adopting the split-file format.

Agents discover input and action formats via `radrust schema`, inspect a revision with `radrust inspect`, and send JSON proposals. Keep the form and Rust source in ordinary files so agents can work from their own tools. In the complete product, include machine-readable screenshot and build results, target diagnostics, and packaging commands.

## Resources, previews, and target builds

Generate each toolkit's standard form resources. Win32 uses dialog resources with a resize adapter where the format cannot express dynamic layout. Qt uses Designer `.ui` files, GTK uses GtkBuilder, and AppKit uses interface resources where feasible. See the [widgetset plan](widgetsets.md) for mappings and integration libraries.

Run native preview in a separate process with validated form data, assets, and sample values. The helper uses the same adapter and layout behavior as the built app. Return rendered frames and control bounds keyed by stable IDs and offer an interactive window for checking input and focus. Use a compatible desktop runner when the IDE host cannot instantiate the selected widgetset. Keep an editor layout view available offline and identify it separately from toolkit preview.

Use one widgetset per executable, scoped SDK dependencies, and ordinary Cargo workspaces for generated apps. Detect Rustup overrides, compiler and linker availability, and toolkit SDK versions. Use RustRover's project trust and Cargo tools for project-controlled builds and native debugging. Validate the setup on the actual build host and document how to package each supported combination. [Rustup overrides](https://rust-lang.github.io/rustup/overrides.html) · [RustRover Cargo run and debug](https://www.jetbrains.com/help/rust/cargo-run-debug-configuration.html)

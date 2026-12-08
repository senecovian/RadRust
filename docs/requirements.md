---
title: RadRust requirements
description: Required capabilities for the complete visual IDE, native widgetsets, CLI, and agent integration.
---

# Product requirements

RadRust must be a complete desktop rapid application development environment for Rust. The visual IDE, native control library, command-line interface, and agent integration are required parts of the product. Developers must be able to take a project from creation through design, implementation, debugging, testing, and distribution using either the visual IDE or the command line.

## Visual IDE and application runtime

- Manage Cargo workspaces, packages, application templates, assets, build profiles, and widgetset selections. Create, open, migrate, and export projects through documented workflows.
- Design multiple forms and dialogs with a palette, canvas, component tree, property inspector, and event inspector. Support layout containers, reusable controls, asset references, keyboard editing, and undo and redo. Use declarative resources for form definitions and toolkit output where supported. Show labels and properties only when they have content or controls to describe.
- Keep form resources under version control with stable IDs and deterministic saves. Preserve application-owned Rust and manual resources when regenerating toolkit files. Bind events to typed Rust handlers and keep bindings intact when controls move or are renamed.
- Provide an integrated Rust editor with navigation, completion, formatting and diagnostics. Support check, build, run, test, and debug workflows, including breakpoints, stepping, and inspection. Export normal Cargo projects and package applications with their documented runtime dependencies.
- Preview forms with the selected widgetset, using user-defined sample values and configurable viewport sizes. Keep preview operations separate from running the application and its handlers.

## Widgetsets and portability

| Desktop OS | Required widgetsets |
| --- | --- |
| Windows | Win32 and Qt 6 Widgets |
| Linux | GTK 4 and Qt 6 Widgets |
| macOS | AppKit and Qt 6 Widgets |

The portable control profile must define the shared behavior supported by the required widgetsets. It must cover forms and dialogs, common text, input and selection controls, buttons, layout, focus, and typed events. Native controls use the selected toolkit's fonts, accessibility, and keyboard conventions. Applications built against the portable profile must use the same form and handler sources across supported targets.

Allow widgetset-specific controls and properties through explicit extensions. Show their impact on portability, preserve their data when another widgetset is active, and report incompatible controls and properties for each configured target. Publish the exact tested OS, CPU, toolkit SDK, and deployment requirements for each supported combination.

## Complete CLI access

Full CLI parity is a release requirement. Every project operation available in the visual IDE must have a documented command-line equivalent. The standalone CLI must run without starting the IDE, native preferences dialogs, or interactive prompts. External AI agents and CI must be able to discover and use the CLI directly. Toolkit-dependent visual checks may use a documented native runner that can be invoked and observed from the CLI.

| Workflow | Required CLI operations |
| --- | --- |
| Project and environment | Initialize, inspect, configure, migrate, and export projects. Discover SDKs, targets, widgetsets, and capability requirements. Set build profiles and diagnose missing prerequisites. |
| Forms and controls | Create, list, rename, copy, and remove forms. Inspect trees and search by stable ID. Add, remove, reorder, and reparent controls. Read and edit layouts, properties, events, bindings, reusable controls, and assets. |
| Rust source and diagnostics | Inspect symbols, definitions, and references. Format and apply source edits. Generate handler stubs, validate bindings, and report file locations and actionable diagnostics. |
| Review and history | Validate batches, generate dry-run diffs, apply or reject reviewed proposals, inspect history, and undo or redo edits. Detect stale revisions and recover from interrupted writes. |
| Preview and testing | Export layout and accessibility information. Request native previews and capture screenshot artifacts through an automated runner. Run unit and UI checks and report results and artifact paths. |
| Build and distribution | Generate toolkit resources, check, build, run, debug, test, package, and export. Select targets explicitly and support scripted breakpoints, stepping, and variable inspection through a debug adapter. |
| Agent sessions | Configure, start, observe, cancel, and resume supported agent sessions. Review proposals, apply authorized changes, and supply permissions through arguments or explicit workspace policy. |

The CLI must document human-readable help, stable exit codes, versioned JSON inputs and results, schemas for discovery, and a machine-readable event stream for long-running work. In structured mode, output must remain parseable when child tools log errors or produce arbitrary text. Accept file and standard-input payloads, accept explicit workspace and target selection, and report progress, failures, and output paths with enough detail for a caller to take the next action. Use timeouts and cancellation for processes that would otherwise block automation.

GUI and CLI actions must share validation, project files, undoable transactions, and output generation. Edits reviewed against an earlier revision must report a conflict if the workspace changed. CI must verify both interfaces produce equivalent project state and generated resources. Any new GUI project operation must include its CLI equivalent, documentation, and parity test before it is considered complete.

## Agent integration

Support any agent that can invoke the CLI. Provide an in-IDE and terminal workflow for ACP sessions, with streaming progress, cancellation, and proposal review. Agents must be able to discover control schemas, widgetset capabilities, project structure, and build results using stable IDs and machine-readable output. A proposed change may combine typed form edits with a Rust diff. Review, authorization, scope limits, and validation must be available through both interfaces. Agent use is optional for developers, and the form designer, CLI, build, and debugging workflows must operate independently of any agent provider.

## Release completion

- Every required workflow completes with working production implementations on the declared desktop targets. Automated test doubles stay in the test suite.
- A developer can design, edit, debug, test, and package a multi-form application in the IDE. An external agent can complete the equivalent workflow through the standalone CLI and documented tooling from a clean checkout.
- Both workflows produce equivalent form state, handler bindings, native resources, and target choices. Real app packages run outside RadRust. Test native control behavior, keyboard navigation, accessibility, resizing, high DPI, file conflicts, and recovery after failures.
- Ship installation instructions, API and CLI reference, versioned schemas, a tested platform and widgetset matrix, and working examples of native application builds and non-interactive agent workflows.

[Project home](index.md) · [Technical plan](architecture.md) · [Development roadmap](roadmap.md)

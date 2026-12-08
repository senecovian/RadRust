---
title: RadRust development roadmap
description: Delivery work and release acceptance for the complete RadRust IDE, CLI, and native widgetsets.
---

# Development roadmap

## Delivery plan

The [product requirements](requirements.md) define the release scope. Complete the linked IDE and CLI workflows together so capabilities can be exercised by developers, agents, and automated tests throughout implementation.

| Workstream | Implementation | Acceptance evidence |
| --- | --- | --- |
| **Project core and CLI** | Define the form schema, stable IDs, typed commands, resource generation, transaction history, and versioned CLI contract. Implement discovery, non-interactive arguments and input, structured errors, review, undo, and redo. | Automated callers can create a multi-form project and apply a reviewed batch in separate CLI invocations. Schema discovery, exit codes, conflict handling, cancellation, and interrupted-write recovery are covered by tests. |
| **Widgetset adapters** | Implement Win32, Qt 6 Widgets, GTK 4, and AppKit. Supply native resource generation, event mapping, preview helpers, and target deployment. Verify Qt on each required OS. | The same portable project generates native resources and uses the same Rust handlers throughout the declared matrix. The Win32 package builds and runs without a Qt installation. Every required combination passes layout, focus, event, and packaging tests. |
| **Visual designer and CLI parity** | Deliver the resource-based IDE shell, canvas, palette, object tree, inspectors, multi-form and reusable controls, assets, native previews, and history. Pair each project operation with a CLI equivalent. | Automated parity tests compare saved forms, handler bindings, preview data, generated resources, and revision history across interfaces. Invalid edits identify the offending control and target in both. |
| **Rust development and distribution** | Implement Cargo workspace and target management, Rust editing and language services, debug adapters, test execution, packaging, and export. Expose project and debug operations through the CLI. | IDE and CLI workflows can modify Rust logic, diagnose an error, inspect a breakpoint, run tests, and produce installable or runnable application artifacts. Exported Cargo projects build independently. |
| **Agent integration** | Support direct terminal agents and hosted ACP sessions. Provide schema and capability discovery, streamed results, proposal review, explicit authorization, and cancellation through the CLI as well as the IDE. | A real configured agent uses CLI output to inspect, edit, preview, test, and package a project from a clean checkout without opening the IDE. Hosted sessions verify review, rejection, recovery, and access boundaries. |

## Architecture validation

| Decision | Evidence needed |
| --- | --- |
| **Portable control behavior** | Compare tab order, label associations, user events, programmatic updates, minimum layout sizes, and resizing across required widgetsets. Cover target-specific controls with capability and validation tests. |
| **Preview parity** | Compare native preview and compiled resources for each widgetset. Check long translated labels, platform font metrics, resize, DPI changes, and keyboard focus order. Prefer native preview helpers when in-process embedding creates event loop or DPI conflicts. |
| **Build and dependency choices** | Confirm Qt SDK and compiler compatibility, resource tooling, and package size. Decide the repo and template licenses with the actual Qt modules and plugins used in the IDE and exported apps. Document each backend's build and distribution prerequisites. [Qt licensing](https://doc.qt.io/qt-6/licensing.html) |
| **CLI reliability** | Run without an IDE process or interactive input. Test structured output with noisy child processes, predictable nonzero exit codes, concurrent edits, timeouts, and recovery after interruption. |

## Release acceptance

Verify every required capability on clean Windows, Linux, and macOS systems using the documented prerequisites and exact support matrix. Run both a visual end-to-end workflow and a standalone CLI workflow against a multi-form project with assets, events, and reusable controls. Require evidence for each widgetset, integrated Rust editing and debugging, packaging, real agent usage, and GUI–CLI equivalence. Publish the requirements matrix and verification results with the complete product.

[Project home](index.md) · [Requirements](requirements.md) · [Technical plan](architecture.md)

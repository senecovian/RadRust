---
title: RadRust development roadmap
description: Milestones for the portable controls, native widgetsets, Rust workflow, and optional AI agents.
---

# Development roadmap

## First release target

A Windows desktop developer can design one utility form, wire one set of Rust handlers, and build it with either Win32 or Qt 6 Widgets from the same Cargo checkout. The sample must use real controls from each widgetset. With a configured agent, the developer can review a proposed form and handler change and verify it on both widgetsets.

| Milestone | Work | Acceptance evidence |
| --- | --- | --- |
| **0. Prove two widgetsets** | Define the smallest shared API that can show a window, edit text, activate a button, and update a label. Generate one Win32 `.rc` dialog and one Qt Widgets `.ui` resource from the same form. Check the `native-gui` reuse option and Qt packaging. | From one Cargo workspace on Windows x64, both binaries render their own toolkit controls and call the same Rust handler. Build and run the Win32 binary on a machine without Qt. Verify resize and tab order in both windows. |
| **1. Build the visual designer** | Create the schema, capability registry, native preview helpers, and Qt Widgets shell. Add the canvas, palette, object tree, inspector, and undo. | A saved form reopens with the same IDs and event bindings. The active widgetset preview uses the same native controls as the exported build. An unsupported property points to the specific control and affected target. Regeneration produces identical files. |
| **2. Complete the Rust workflow** | Ship one desktop template with Win32 and Qt binary packages. Add event wiring, editor handoff, target selection, Cargo output, and diagnostics. | A developer can build the sample from scratch, switch widgetsets, close RadRust, and build both binaries from a terminal. Regeneration preserves edited Rust handlers, and a compiler error opens the correct file and location. |
| **3. Add a reviewable agent** | Connect ACP v1, stream progress, support cancellation, and review form commands and Rust changes. Validate agent isolation on Windows. | A fake agent and one real adapter propose input validation. The same change passes both widgetset checks. Rejecting changes leaves the working tree clean. Stale or invalid proposals produce a clear diagnostic. Validate process access, file boundaries, and permission prompts before enabling the real adapter. |
| **4. Package a Windows preview** | Publish the sample, setup guidance, a Windows IDE package, and the first widgetset support matrix. | On clean Windows x64 test machines, follow the sample with the documented prerequisites, then verify both packaged apps, including Qt runtime deployment. Record keyboard, accessibility, resizing, DPI, and localization smoke test results. |
| **5. Extend desktop coverage** | Build the Qt target separately for Linux and macOS. Add GTK 4 and AppKit targets using the same form contract. Start with one tested configuration for each. | The unchanged sample form and Rust handlers build and pass the shared behavior tests on each added widgetset. Verify packaging on the target OS before listing the combination as supported. |

## Decisions to validate before committing to the stack

| Decision | Evidence needed |
| --- | --- |
| **Portable contract** | Share the same core schema and Rust handler across the Win32 and Qt smoke tests. Check tab order, label associations, user events, programmatic updates, minimum layout sizes, and resizing. Add controls only as each supported widgetset can meet the behavior contract. |
| **Preview parity** | Compare native preview and compiled resources for each widgetset. Check long translated labels, platform font metrics, resize, DPI changes, and keyboard focus order. Prefer native preview helpers when in-process embedding creates event loop or DPI conflicts. |
| **Build and dependency choices** | Confirm Qt SDK and compiler compatibility, resource tooling, and package size. Decide the repo and template licenses with the actual Qt modules and plugins used in the IDE and exported apps. Document each backend's build and distribution prerequisites. [Qt licensing](https://doc.qt.io/qt-6/licensing.html) |
| **Safety of builds and agents** | Confirm explicit user actions for builds in a newly opened workspace. Verify cancellation of child processes, that an agent cannot edit the source tree before approval, and that retries after interrupted writes cannot corrupt a form. |

## Later releases

- Multiple forms, dialogs, asset management, custom controls, and reusable layouts.
- Integrated Rust editor and debugger if external editor handoff limits the workflow in practice.
- Additional OS and CPU combinations after the portable sample passes on the target platform.
- Additional ACP adapters and optional MCP form tools after the user review flow is proven.
- Native resource import and additional widgetsets once there is a concrete project to test.

[Project home](index.md) · [Technical plan](architecture.md)

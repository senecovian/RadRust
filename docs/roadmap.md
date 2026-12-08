---
title: RadRust development roadmap
description: Milestones for the designer, Cargo workflow, and optional AI agents.
---

# Development roadmap

## First release target

A Windows desktop developer can design a small utility window, wire a button to Rust, close RadRust, and run the app from a normal Cargo checkout. With a configured agent, the developer can review one change that touches the form and the Rust handler, apply it, and verify the result.

| Milestone | Work | Acceptance evidence |
| --- | --- | --- |
| **0. Compare and prototype** | Compare upstream Slint design tooling and Ruxel Studio against the reference app. Try a Slint shell with a small canvas, interpreter preview, and a call into Rust. Check Windows packaging and dependency terms. | Record the time and friction from an empty project to the same working form in each tool. Capture a working resize and event demo. Decide whether to reuse upstream design tooling, ship a standalone shell, or use an editor extension. |
| **1. Save and render a form** | Define the first schema, widget registry, commands, history, file storage, and Slint generator. Build a single-form canvas, palette, tree, and inspector. | A saved form opens with the same component IDs and hierarchy. A move, a property edit, and an event binding survive a save and reload. Undo restores the previous state. Regenerating the same form produces identical files. Preview and exported display are compared across window sizes and DPI settings. |
| **2. Complete the Rust workflow** | Ship one desktop template. Add event wiring, open-in-editor, package and target selection, Cargo checks, the run command, and diagnostics. | A new user builds the reference form from scratch. Clicking its button updates the status message through a Rust handler. The app builds and runs from a terminal outside RadRust. A compiler error opens the correct file and location. Regeneration preserves edited Rust handlers. |
| **3. Add a reviewable agent** | Connect ACP v1, stream progress, support cancellation, review form commands and Rust changes, and validate agent isolation on Windows. | A fake agent and one real adapter propose input validation. The developer can inspect and accept or reject the batch. Rejected changes leave the working tree clean. A stale proposal or malformed action is rejected with a clear message. Tests verify process access, file boundaries, and permission prompts before enabling the real adapter. |
| **4. Package a preview release** | Add setup guidance, a Windows release package, a sample project, and regression tests around the release workflow. | On a clean Windows x64 test machine, install RadRust and follow the sample from a blank project to an exported app using the documented prerequisites. Share results for keyboard navigation, resizing, high DPI, invalid forms, and switching between workspaces. |

## Decisions to validate before committing to the stack

| Decision | Evidence needed |
| --- | --- |
| **Build, integrate, or contribute upstream** | Compare Slint's current design mode, its announced Visual Editor, and Ruxel Studio. Check their public integration points and maintenance activity. Reassess the standalone IDE if an extension can deliver the same reference workflow with less work. |
| **Preview parity and embedding** | Confirm stable APIs can render the chosen form and align selection markers without relying on Slint's internal crates. Compare text metrics, theme, resize, DPI, and focus order against a compiled export. Evaluate a separate preview window before replacing the renderer. |
| **Licensing and distribution** | Decide the repo and template licenses when prototype dependencies are known. Compare Slint's GPL, royalty-free with attribution, and paid terms for both the IDE and sample exports. Confirm requirements for the actual interpreter and any upstream editor code that would be redistributed. [Slint license options](https://github.com/slint-ui/slint#license) |
| **Safety of builds and agents** | Confirm explicit user actions for builds in a newly opened workspace. Verify cancellation of child processes, that an agent cannot edit the source tree before approval, and that retries after interrupted writes cannot corrupt a form. |

## Later releases

- Multiple forms, dialogs, asset management, custom controls, and reusable layouts.
- Integrated Rust editor and debugger if external editor handoff limits the workflow in practice.
- Linux and macOS release testing, packaging, and accessibility verification.
- Additional ACP adapters and optional MCP form tools after the user review flow is proven.
- Imports or a second form backend only after a concrete use case exposes the limits of the first exporter.

[Project home](index.md) · [Technical plan](architecture.md)

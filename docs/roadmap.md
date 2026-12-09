---
title: RadRust release roadmap
description: Implementation order and release checks
---

Start with the path from an existing Visual Studio installation to a working Rust binary. Each milestone has an exit criterion that can be demonstrated in the IDE.

| Milestone | Build | Exit criterion |
| --- | --- | --- |
| 0. Verify the host APIs | Create a minimal VSIX in the Visual Studio experimental instance. Connect an installed rust-analyzer to an existing Cargo workspace and launch a Cargo-built program through the native debugger. | Completion and go-to-definition work on Rust code. A breakpoint in `main.rs` binds and stepping works. Record which SDK APIs and any in-process adapter are needed. |
| 1. First project and setup | Add the setup pane and **New Rust Project** command. Detect installed tools, download missing Rust components, resume after Visual Studio Installer, and open the generated project. | On an x64 Windows VM with only base Visual Studio installed, complete setup from RadRust, create a binary, and run it without a terminal. On a machine with a working toolchain, the same flow skips downloads. |
| 2. Daily Cargo workflow | Add workspace and target selection, rust-analyzer lifecycle, check, build, run, test, format, Clippy, and output. Wire native debug to the verified launch API. | An existing multi-package workspace opens directly. A selected binary runs and debugs, its tests run, a compiler error is navigable, and canceling a build cleans up its processes. |
| 3. Preview and release | Package the VSIX, document the support matrix, and test the installer and project workflow across supported Visual Studio editions. Ship a GitHub preview before Marketplace submission. | Setup survives offline or proxy failure, restart, and retry. A pinned workspace keeps its toolchain and a fresh clone only runs project tooling after trust. Upgrade and uninstall preserve existing Rust tools. |
| 4. Desktop RAD pilot | Add a Slint template and preview. Add a layout canvas, palette, inspector, and undo for the supported form subset after proving the round trip. Document the same workflow for terminal-based agents. | A developer creates a responsive form in Visual Studio, wires a Rust callback, and builds it with Cargo. A hand edit or agent proposal is visible in an ordinary diff and survives a designer round trip. |

## Release checks

- Run the setup matrix with no Rust or C++ tools, a complete install, and a partial install. Test pending reboot, failed elevation, and simultaneous setup requests from two Visual Studio instances.
- Exercise a stable workspace and one pinned to a different toolchain. Check paths with spaces and non-ASCII characters, multiple binary targets, and a workspace with a custom Cargo target directory.
- Verify diagnostics and native debug with a breakpoint, source stepping, arguments, working directory, and a normal stop. Record which Rust types Visual Studio can inspect.
- Verify the onboarding pane with keyboard navigation, light and dark themes, high DPI, and a narrow tool window. Conditional rows collapse with their labels and controls.

Start Window placement, native Test Explorer integration, ARM64, and mixed Rust/C++ solution integration each need their own compatibility check after the desktop x64 Cargo experience is proven.

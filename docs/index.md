---
title: RadRust
description: Rust development in Visual Studio
---

RadRust is a planned Visual Studio 2026 extension for developers who want to start a Rust project without assembling the toolchain by hand. It brings upstream Rust and Cargo into the Visual Studio editor, debugger, and project workflow.

## What the first release aims to do

- **Create a project.** Choose **New Rust Project**, select a binary or library, and open the resulting Cargo project directly in Visual Studio.
- **Set up Rust in one flow.** RadRust detects your installed tools and offers to download what is missing. If the Windows linker or SDK needs to be added, Visual Studio Installer handles that step and RadRust resumes setup afterward.
- **Open a workspace you already have.** Use Visual Studio's folder view. RadRust reads the Cargo workspace, respects its selected toolchain, and lets you pick a package and target.
- **Stay inside the IDE.** Get completion, navigation, and diagnostics from rust-analyzer. Build, run, test, format, and lint with Cargo tools. The native debugging milestone adds breakpoints and stepping for Windows executables built with the MSVC Rust target.

## What comes after the Cargo workflow

The desktop milestone adds a project template and a designer with a control palette, layout canvas, and property inspector. Forms live in editable declarative files next to the Rust code, so developers and AI agents can propose changes as normal source diffs.

RadRust is in planning. Read the [technical plan](architecture.html) and [release roadmap](roadmap.html).

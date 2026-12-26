# RadRust

RadRust is a standalone, cross-platform RAD IDE for Rust, inspired by Delphi and Lazarus. Design forms visually, build interfaces with drag-and-drop tools, and develop native desktop applications through a unified component model, integrated development environment, and agent-friendly CLI.

It is written in Rust with [wxDragon](https://github.com/AllenDang/wxDragon) (wxWidgets); the IDE and the apps it generates both use native widgets.

> [!WARNING]
> **This project is entirely vibecoded, for fun, as an experiment.** An AI agent wrote the code. Don't expect production quality, support or stability, and don't trust it with work you can't afford to lose.

![RadRust designing a form](docs/screenshot.png)

## What it does

- Form designer that shows your form as a real native window; drag components from the palette onto it
- One component model behind the palette, inspector, code generator and CLI
- `rad-cli`, a JSON command line for scripts and AI agents ([AGENTS.md](AGENTS.md))
- A workspace with a tabbed component palette, object tree, object inspector, project inspector and code explorer
- About 45 components: standard controls, lists, grid, tree, pickers, containers, menus, toolbar, status bar, timer and dialogs
- Double-click a control to create its Rust event handler
- Code editor with highlighting, simple completion, find/replace and compiler messages you can double-click
- Dark, light or system theme
- Generates ordinary Cargo projects that build without the IDE

Not there: debugger, rust-analyzer integration, installer.

## Platforms

| Platform | State |
|---|---|
| Windows x64 | Developed and tested here |
| Linux, macOS | Code paths exist and CI builds them; nobody has run the IDE there. The designer shows a drawn approximation instead of the real window | Much of the above has never been exercised by hand; see [docs/status.md](docs/status.md) for what is actually verified.

## Prerequisites

Rust (stable), plus:

- Windows: Visual Studio with the C++ workload (including CMake) and LLVM's `libclang.dll` (install LLVM, or set `LIBCLANG_PATH`)
- Debian/Ubuntu: `libgtk-3-dev libgl1-mesa-dev libglu1-mesa-dev libxtst-dev libclang-dev cmake ninja-build`
- macOS: Xcode command line tools, CMake, Ninja

## Build and run

On Windows:

```powershell
.\build.ps1
```

On Linux and macOS:

```sh
cargo build --release --workspace
```

```powershell
.\target\release\radrust.exe
```

The first build compiles wxWidgets and takes several minutes.

| Task | Command |
|---|---|
| Core tests | `.\build.ps1 test --release -p rad-core` |
| Open or create a project | `radrust.exe <dir>` or `radrust.exe --new <dir>` |
| Toolchain report | `.\target\release\rad-cli.exe doctor` |
| Check generated code is current | `.\target\release\rad-cli.exe generate <dir> --check` |
| End-to-end test (hidden desktop) | `.\tests\native\journey.ps1` |

## First application

1. File → New Rust Desktop Application.
2. Click a component in the palette, then click the form.
3. Name it in the inspector's `(Name)` row.
4. Double-click a button to create its handler. `ui.<name>` reaches every control.
5. Ctrl+Shift+F9 runs. F12 toggles between form and code.

For a second window, use File → New Form and call `crate::generated::<form>::open()` from a handler.

## Project layout

`forms/*.rad.json` holds layout and event links. `src/forms/*.rs` is your code. `src/generated/*` is rewritten by the IDE; commit it so the project builds with plain `cargo build`.

In this repository, `crates/rad-core` is the model, code generator and CLI, and `crates/radrust` is the IDE.

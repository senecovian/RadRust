# Status (2026-12-26)

## Verified
`.\tests\native\journey.ps1` 15/15 with palette drag-and-drop. 7 rad-core tests, including atomic CLI edits. A CLI-created app builds. The native designer was checked by screenshot against the running app (menu, toolbar, status bar, all components).

Harness drives the real window with Win32 messages on a hidden desktop. Not covered by it: physical mouse/keyboard input, menu accelerators (commands sent by id), modal dialogs, screenshots of running canvas at other DPI.

## Capability matrix
| Area | State |
|---|---|
| Model, validation, undo, codegen, CLI, journey | verified |
| Components: standard, additional, common, containers (notebook, splitter, scrollbox, group box), pickers, menu/toolbar/status bar/timer/dialogs | compile + launch; events and runtime behaviour beyond Button/TextCtrl not exercised |
| Dark/light/system theme, icon palette, object tree, inspector, project inspector, code explorer | dark verified; light/system unverified |
| Highlighting, completion, auto-indent, brace match, comment, replace, find in files, bookmarks, close page, items editor, context menu, release build, run parameters | implemented, not exercised |
| Multi-select, align, clipboard, sizers, grid layout, anchors, Add Form, recovery, trust prompt, Stop/Test/Clippy/Format | implemented, not exercised |
| Lazarus gaps: debugger, semantic code insight (rust-analyzer), menu designer, visual anchor/tab-order editors, packages/custom components, data controls, SQL, project options dialog, IDE options, form inheritance, i18n, printing | not built |
| Agent CLI (components, show, apply, build) | verified on Windows; `run` not exercised |
| Installer, other DPI, accessibility | unverified/not built |

## Known issues
- wxDragon 0.9.25 `ListBox::on_item_double_clicked` never fires; native mouse double-click is bound instead.
- Events tab is a list, not a property grid.
- Windows designer captures a real off-screen window; Linux/macOS fall back to drawn proxies with estimated sizer positions.
- Designer: dragging the title bar, resizing a sizer layout and zoom are implemented, not exercised.
- Linux/macOS: compile checked only by CI (not yet run); never run interactively.
- Native calendar stays light in dark mode.

## Next failing test
Extend journey: resize the running window and assert anchored and vbox child rectangles.

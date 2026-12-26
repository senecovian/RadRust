# Status (2026-12-26)

## Verified
`.\tests\native\journey.ps1` 15/15 on the Lazarus-style dark UI. All registry components (+ second form) compile into one app that launches. 6 rad-core tests pass. Dark design and code views checked by screenshot.

Harness drives the real window with Win32 messages on a hidden desktop. Not covered by it: physical mouse/keyboard input, menu accelerators (commands sent by id), modal dialogs, screenshots of running canvas at other DPI.

## Capability matrix
| Area | State |
|---|---|
| Model, validation, undo, codegen, CLI, journey | verified |
| Components: standard, additional, common, containers (notebook, splitter, scrollbox, group box), pickers, menu/toolbar/status bar/timer/dialogs | compile + launch; events and runtime behaviour beyond Button/TextCtrl not exercised |
| Dark/light/system theme, icon palette, object tree, inspector, project inspector, code explorer | dark verified; light/system unverified |
| Highlighting, completion, auto-indent, brace match, comment, replace, find in files, bookmarks, close page, items editor, context menu, release build, run parameters | implemented, not exercised |
| Multi-select, align, clipboard, sizers, grid layout, anchors, Add Form, recovery, trust prompt, Stop/Test/Clippy/Format | implemented, not exercised |
| Lazarus gaps: debugger, semantic code insight (rust-analyzer), preview, menu designer, visual anchor/tab-order editors, packages/custom components, data controls, SQL, project options dialog, IDE options, form inheritance, i18n, printing | not built |
| Installer, other DPI, accessibility, Linux/macOS | unverified/not built |

## Known issues
- wxDragon 0.9.25 `ListBox::on_item_double_clicked` never fires; native mouse double-click is bound instead.
- Events tab is a list, not a property grid.
- Designer draws proxies; sizer positions are estimates.
- Native calendar stays light in dark mode.

## Next failing test
Extend journey: resize the running window and assert anchored and vbox child rectangles.

# RadRust

**The Lazarus workflow for Rust, inside RustRover.**

RadRust aims for one-to-one workflow parity with Lazarus. Create a form application, place components from the palette, edit properties and events in the Object Inspector, write handlers in Rust, then build, run, and debug the desktop app from the same project. RustRover supplies the editor, Cargo integration, and debugger. RadRust supplies the visual designer and component model.

![RadRust work in progress in RustRover](assets/radrust-wip.png)

*Work in progress. The screenshot shows the current Form Application template and designer.*

## What we're building

- **Form design.** A component palette, component tree, visual layout with alignment and resize tools, and an Object Inspector with Properties and Events.
- **Forms and Rust together.** Declarative form resources in source control. Double-click an event to create or open its Rust handler, then run the same form you designed.
- **One component model, multiple widgetsets.** A portable set of controls and events mapped to Win32 on Windows, GTK on Linux, and AppKit on macOS, with Qt Widgets as a common backend across desktop platforms. [Lazarus widgetset model](https://www.lazarus-ide.org/index.php?page=features)
- **The same workflow from the terminal.** Project and designer operations have a standalone CLI for scripting, CI, and AI agents. Agent edits can be reviewed on the form and as a source diff before applying them.

## Current build

In RustRover, choose **File → New → Project → Form Application**. Place controls in **Design** and edit them in the inspector. The plugin and CLI support form creation, control edits, proposal review, and Win32 dialog resource export. The next milestone is to run a form as a native window and hit a breakpoint in a Rust event handler.

# RadRust

RadRust brings Delphi-style visual RAD to RustRover and follows Lazarus's widgetset model for native desktop apps on Windows, Linux, and macOS. The project is a work in progress, with a visual form designer and standalone CLI available to try. RustRover supplies Rust editing, Cargo integration, debugging, and version control. [RustRover Cargo run and debug](https://www.jetbrains.com/help/rust/cargo-run-debug-configuration.html)

The portable control profile targets **Win32** on Windows, **GTK 4** on Linux, and **AppKit** on macOS, with **Qt 6 Widgets** as a common backend across all three. Forms describe the controls, layout, and events, and each widgetset supplies its own controls. [Widgetset plan](docs/widgetsets.md)

AI agents can inspect the form schema and submit a validated batch using the CLI. In RustRover, the designer shows the proposed form and source diff. The developer can apply or discard the batch, then continue editing properties visually. CI can run the same validation without RustRover or an IDE account.

## Build and try the designer

The current implementation ships a RustRover 2026.3 plugin and a standalone Rust CLI. The designer renders a layout view of version-one form documents. The CLI currently supports creating and inspecting projects, reviewing and applying proposals, and exporting Win32 dialog resources. Native preview, application generation, and the other widgetsets are part of the [release roadmap](docs/roadmap.md).

1. Build the CLI with `cargo build --locked -p radrust-cli`. Set `RADRUST_CLI` to the absolute path of the resulting executable before launching RustRover, or run `cargo install --locked --path crates/cli` to install it in the default Cargo binary directory.
2. With JDK 25, run `java BuildPlugin.java "<RustRover installation>"` from `rustrover-plugin/`. On macOS, pass the path to `RustRover.app`. The plugin archive is `rustrover-plugin/build/RadRust.zip`.
3. Install the archive in RustRover using **Settings → Plugins → Install Plugin from Disk**. Open [the support request form](examples/support-request.radform.json) and select **Design**. Use **Review Proposal…** to open [the matching example proposal](examples/support-request.proposal.json) before changing the form. Select a component from the palette and click the canvas to place it. Drag a control to move it, or double-click a property to edit its value. [RustRover plugin installation](https://www.jetbrains.com/help/rust/managing-plugins.html#install_plugin_from_disk)

RustRover is installed and licensed separately. JetBrains offers a free non-commercial license and a paid subscription for commercial use. [JetBrains RustRover licensing](https://www.jetbrains.com/help/rust/register.html)

Read the [project overview](docs/index.md), [product requirements](docs/requirements.md), and [technical design](docs/architecture.md).

## GitHub Pages

The site source is `docs/`. To publish it from GitHub, use **Settings → Pages → Deploy from a branch** and select `main` and `/docs`. [GitHub Pages publishing settings](https://docs.github.com/en/pages/getting-started-with-github-pages/configuring-a-publishing-source-for-your-github-pages-site)

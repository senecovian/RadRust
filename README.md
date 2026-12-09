# RadRust

RadRust is a planned **Lazarus-style visual RAD extension for Rust** in Visual Studio 2026. Design a form once, wire its events to Rust, and build it with the GUI toolkit chosen for each desktop target. The designer runs in Visual Studio on Windows. The applications target Windows, Linux, and macOS.

The first widgetsets are **Win32**, **GTK 4**, **AppKit**, and **Qt 6 Widgets**. A shared set of controls, layouts, and events maps to real toolkit controls. A project can use a platform widgetset on each OS or use Qt Widgets across all three. Toolkit-specific controls are available when the selected targets support them. [Lazarus widgetsets](https://lazarus-ccr.sourceforge.io/docs/lcl/lclplatformdef/lclplatformdirnames.html) · [Qt supported platforms](https://doc.qt.io/qt-6/supported-platforms.html)

RadRust will guide setup for upstream Rust and the selected toolkit, open ordinary Cargo workspaces, and generate toolkit resources such as Win32 dialogs and Qt Designer forms. Form files and typed Rust handlers stay in source control. The designer and command line share the same validation, generation, and preview workflows so developers, CI, and AI agents can work from the same project files.

The repository currently contains the project plan. Read the [project overview](docs/index.md), [product requirements](docs/requirements.md), [technical plan](docs/architecture.md), [widgetset plan](docs/widgetsets.md), and [release roadmap](docs/roadmap.md).

## GitHub Pages

The site source is `docs/`. To publish it from GitHub, use **Settings → Pages → Deploy from a branch** and select `main` and `/docs`. [GitHub Pages publishing settings](https://docs.github.com/en/pages/getting-started-with-github-pages/configuring-a-publishing-source-for-your-github-pages-site)

# RadRust

RadRust is a planned Visual Studio 2026 extension for Rust on Windows. Create a Cargo project or open an existing workspace, install missing prerequisites from inside Visual Studio, and use the IDE to edit, build, run, test, and debug it.

RadRust uses upstream Rust. Rustup manages the compiler, Cargo, and toolchain components. Rust-analyzer provides editing features. Visual Studio supplies the editor, diagnostics UI, and native debugger. Rust's Windows MSVC target uses Microsoft's C++ linker and Windows SDK. [Rust on Windows](https://github.com/rust-lang/rustup/blob/main/doc/user-guide/src/installation/windows-msvc.md)

The first release focuses on everyday Cargo development and a first-run setup that reuses the tools already installed. A later milestone adds a declarative desktop form designer and lets agents propose changes as ordinary source diffs.

The repository currently contains the project plan. Read the [project overview](docs/index.md), [technical plan](docs/architecture.md), and [release roadmap](docs/roadmap.md).

## GitHub Pages

The site source is `docs/`. To publish it from GitHub, use **Settings → Pages → Deploy from a branch** and select `main` and `/docs`. [GitHub Pages publishing settings](https://docs.github.com/en/pages/getting-started-with-github-pages/configuring-a-publishing-source-for-your-github-pages-site)

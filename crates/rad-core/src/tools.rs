use serde_json::Value;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};

#[derive(Clone, Debug)]
pub struct Diagnostic {
    pub level: String,
    pub message: String,
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub rendered: String,
}

#[derive(Debug)]
pub enum Output {
    Line(String),
    Diagnostic(Diagnostic),
    Executable(PathBuf),
    Done(bool),
}

pub fn parse_message(line: &str) -> Option<Output> {
    let v: Value = serde_json::from_str(line).ok()?;
    match v["reason"].as_str()? {
        "compiler-message" => {
            let m = &v["message"];
            let spans = m["spans"].as_array()?;
            if m["level"] == "failure-note" {
                return None;
            }
            let span = spans.iter().find(|s| s["is_primary"] == true);
            Some(Output::Diagnostic(Diagnostic {
                level: m["level"].as_str()?.into(),
                message: m["message"].as_str()?.into(),
                file: span.and_then(|s| s["file_name"].as_str()).unwrap_or("").replace('\\', "/"),
                line: span.and_then(|s| s["line_start"].as_u64()).unwrap_or(0) as usize,
                column: span.and_then(|s| s["column_start"].as_u64()).unwrap_or(0) as usize,
                rendered: m["rendered"].as_str().unwrap_or("").into(),
            }))
        }
        "compiler-artifact" => v["executable"].as_str().map(|e| Output::Executable(e.into())),
        _ => None,
    }
}

fn run(cmd: &str, args: &[&str]) -> Option<String> {
    let o = hidden(Command::new(cmd).args(args)).output().ok()?;
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).trim().to_string())
}

fn hidden(c: &mut Command) -> &mut Command {
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(c, 0x0800_0000);
    c
}

pub fn visual_studio() -> Option<PathBuf> {
    let pf = std::env::var("ProgramFiles(x86)").ok()?;
    run(&format!("{pf}\\Microsoft Visual Studio\\Installer\\vswhere.exe"), &["-latest", "-products", "*", "-requires", "Microsoft.VisualStudio.Component.VC.Tools.x86.x64", "-property", "installationPath"]).filter(|s| !s.is_empty()).map(Into::into)
}

pub fn libclang() -> Option<PathBuf> {
    let has = |d: &Path| d.join("libclang.dll").is_file();
    if let Some(d) = std::env::var_os("LIBCLANG_PATH").map(PathBuf::from).filter(|d| has(d)) {
        return Some(d);
    }
    let exe = std::env::current_exe().ok()?;
    let local = exe.ancestors().map(|a| a.join(".tools/libclang")).find(|p| p.is_dir());
    let mut stack: Vec<PathBuf> = local.into_iter().chain([PathBuf::from("C:/Program Files/LLVM/bin")]).collect();
    while let Some(d) = stack.pop() {
        if has(&d) {
            return Some(d);
        }
        stack.extend(std::fs::read_dir(&d).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()));
    }
    None
}

pub fn build_env() -> Vec<(String, String)> {
    let mut env = vec![];
    if std::env::var_os("VSCMD_VER").is_none()
        && let Some(vs) = visual_studio()
    {
        let bat = vs.join("VC\\Auxiliary\\Build\\vcvars64.bat");
        let mut c = Command::new("cmd");
        #[cfg(windows)]
        std::os::windows::process::CommandExt::raw_arg(&mut c, format!("/u /d /s /c \"\"{}\" >nul && set\"", bat.display()));
        if let Ok(o) = hidden(&mut c).output() {
            let wide: Vec<u16> = o.stdout.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
            env.extend(String::from_utf16_lossy(&wide).lines().filter_map(|l| l.split_once('=')).map(|(a, b)| (a.to_string(), b.to_string())));
        }
    }
    if let Some(d) = libclang() {
        env.push(("LIBCLANG_PATH".into(), d.display().to_string()));
    }
    env
}

fn user_dir(windows: &str, xdg: &str, mac: &str, unix: &str) -> Option<PathBuf> {
    let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    if cfg!(windows) {
        var(windows)
    } else if cfg!(target_os = "macos") {
        var("HOME").map(|h| h.join(mac))
    } else {
        var(xdg).or_else(|| var("HOME").map(|h| h.join(unix)))
    }
}

pub fn config_dir() -> PathBuf {
    std::env::var_os("RADRUST_CONFIG_DIR").map(PathBuf::from).unwrap_or_else(|| user_dir("APPDATA", "XDG_CONFIG_HOME", "Library/Application Support", ".config").unwrap_or_default().join("RadRust"))
}

pub fn target_dir() -> Option<PathBuf> {
    std::env::var_os("RADRUST_TARGET_DIR").map(PathBuf::from).or_else(|| user_dir("LOCALAPPDATA", "XDG_CACHE_HOME", "Library/Caches", ".cache").map(|d| d.join("RadRust/build-cache")))
}

pub fn doctor() -> String {
    let env = build_env();
    let path = env.iter().find(|e| e.0.eq_ignore_ascii_case("path")).map(|e| e.1.clone()).unwrap_or_else(|| std::env::var("PATH").unwrap_or_default());
    let on_path = |exe: &str| std::env::split_paths(&path).any(|d| d.join(exe).is_file());
    let mut o = String::new();
    let mut line = |name: &str, value: Option<String>, fix: &str| {
        o += &match value {
            Some(v) => format!("ok      {name}: {v}\n"),
            None => format!("MISSING {name}: {fix}\n"),
        };
    };
    line("rustc", run("rustc", &["-V"]), "install Rust with rustup (x86_64-pc-windows-msvc)");
    line("cargo", run("cargo", &["-V"]), "install Rust with rustup");
    if !cfg!(windows) {
        line("C++ compiler", run("c++", &["--version"]).and_then(|v| v.lines().next().map(str::to_string)), "install g++ or clang");
        line("cmake", run("cmake", &["--version"]).and_then(|v| v.lines().next().map(str::to_string)), "install cmake");
        line("ninja", run("ninja", &["--version"]), "install ninja-build");
        if cfg!(target_os = "linux") {
            line("GTK 3 headers", run("pkg-config", &["--modversion", "gtk+-3.0"]), "install libgtk-3-dev");
        }
        line("rust-analyzer", run("rust-analyzer", &["--version"]), "optional: rustup component add rust-analyzer");
        return o;
    }
    line("Visual C++ x64 tools", visual_studio().map(|_| "found".into()), "install the 'Desktop development with C++' workload");
    for t in ["cl.exe", "link.exe", "rc.exe", "cmake.exe", "ninja.exe"] {
        line(t, on_path(t).then(|| "on build PATH".into()), "add the C++ CMake tools and Windows SDK in the Visual Studio Installer");
    }
    line("libclang.dll", libclang().map(|_| "found".into()), "install LLVM or set LIBCLANG_PATH to the folder holding libclang.dll");
    line("rust-analyzer", run("rust-analyzer", &["--version"]), "optional: rustup component add rust-analyzer");
    o
}

pub struct Job {
    child: Child,
    pub rx: Receiver<Output>,
    open: usize,
    done: bool,
}

fn pump(r: impl Read + Send + 'static, tx: Sender<Output>) {
    std::thread::spawn(move || {
        let mut r = BufReader::new(r);
        let mut buf = vec![];
        while r.read_until(b'\n', &mut buf).is_ok_and(|n| n > 0) {
            let line = String::from_utf8_lossy(&buf).trim_end().to_string();
            buf.clear();
            let out = if line.starts_with('{') { parse_message(&line) } else { Some(Output::Line(line)) };
            if out.is_some_and(|o| tx.send(o).is_err()) {
                break;
            }
        }
        let _ = tx.send(Output::Done(true));
    });
}

impl Job {
    pub fn start(program: &Path, args: &[&str], cwd: &Path, env: &[(String, String)]) -> std::io::Result<Self> {
        let mut c = Command::new(program);
        c.args(args).current_dir(cwd).envs(env.iter().cloned()).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut c, 0);
        let mut child = hidden(&mut c).spawn()?;
        let (tx, rx) = channel();
        if let Some(o) = child.stdout.take() {
            pump(o, tx.clone());
        }
        if let Some(e) = child.stderr.take() {
            pump(e, tx);
        }
        Ok(Self { child, rx, open: 2, done: false })
    }

    pub fn cargo(args: &[&str], cwd: &Path, env: &[(String, String)]) -> std::io::Result<Self> {
        Self::start(Path::new("cargo"), args, cwd, env)
    }

    pub fn poll(&mut self, limit: usize) -> Vec<Output> {
        let mut out = vec![];
        while out.len() < limit {
            match self.rx.try_recv() {
                Ok(Output::Done(_)) => self.open -= 1,
                Ok(o) => out.push(o),
                Err(_) => break,
            }
        }
        if self.open == 0
            && !self.done
            && let Ok(Some(status)) = self.child.try_wait()
        {
            self.done = true;
            out.push(Output::Done(status.success()));
        }
        out
    }

    pub fn finished(&self) -> bool {
        self.done
    }

    pub fn kill(&mut self) {
        if !self.done {
            let id = self.child.id().to_string();
            let mut stop = if cfg!(windows) { Command::new("taskkill") } else { Command::new("kill") };
            if cfg!(windows) {
                stop.args(["/T", "/F", "/PID", &id]);
            } else {
                stop.args(["-KILL", "--", &format!("-{id}")]);
            }
            let _ = hidden(&mut stop).output();
            let _ = self.child.wait();
            self.done = true;
        }
    }
}

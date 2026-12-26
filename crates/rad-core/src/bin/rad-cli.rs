use rad_core::{agent, project::Project, tools};
use serde_json::{Value, json};
use std::io::Read;
use std::path::Path;

const USAGE: &str = "rad-cli - RadRust from the command line. Output is JSON; errors go to stderr with exit code 1.
  doctor                              toolchain report (text)
  components [kind]                   component model: properties, types, defaults, events
  new <dir>                           create an application
  forms <dir>                         list forms
  show <dir> <form>                   component tree of a form
  apply <dir> <form> <ops>            atomic edits; <ops> is a JSON array, a file, or - for stdin
  add-form <dir> <FormName>
  startup <dir> <FormName>
  validate <dir>
  generate <dir> [--check]
  build <dir> [--release]             compiler diagnostics as JSON
  run <dir> [--release] [-- args]
ops: {op:add,kind,name?,parent?,bounds?,props?} {op:set,target,props?,bounds?} {op:rename,target,name}
     {op:remove,target} {op:layout,target,kind} {op:reparent,target,parent,index?} {op:bind,target,event} {op:unbind,target,event}";

fn open(dir: &str) -> Result<Project, String> {
    Project::open(Path::new(dir))
}

fn cargo(dir: &str, verb: &str, release: bool, rest: &[&str]) -> Result<Value, String> {
    let project = open(dir)?;
    let mut args = vec![verb, "--message-format=json"];
    if release {
        args.push("--release");
    }
    if !rest.is_empty() {
        args.push("--");
        args.extend(rest);
    }
    let mut env = tools::build_env();
    if std::env::var_os("CARGO_TARGET_DIR").is_none()
        && let Some(d) = tools::target_dir()
    {
        env.push(("CARGO_TARGET_DIR".into(), d.display().to_string()));
    }
    let mut job = tools::Job::cargo(&args, &project.root, &env).map_err(|e| format!("cannot start cargo: {e}"))?;
    let (mut diagnostics, mut executable, mut log) = (vec![], None, vec![]);
    loop {
        for o in job.poll(1000) {
            match o {
                tools::Output::Line(l) => log.push(l),
                tools::Output::Diagnostic(d) => diagnostics.push(json!({"level": d.level, "message": d.message, "file": d.file, "line": d.line, "column": d.column, "rendered": d.rendered})),
                tools::Output::Executable(e) => executable = Some(e),
                tools::Output::Done(ok) => {
                    let tail = if ok { vec![] } else { log.split_off(log.len().saturating_sub(30)) };
                    let out = json!({"ok": ok, "executable": executable, "diagnostics": diagnostics, "log": tail});
                    return if ok { Ok(out) } else { Err(out.to_string()) };
                }
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

fn run(a: &[&str]) -> Result<Value, String> {
    let release = a.contains(&"--release");
    match a {
        ["components"] => agent::components(None),
        ["components", kind] => agent::components(Some(kind)),
        ["new", dir] => {
            let path = Path::new(dir);
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("app");
            Project::create(path, name).map(|p| agent::forms(&p))
        }
        ["forms", dir] => open(dir).map(|p| agent::forms(&p)),
        ["show", dir, form] => agent::show(&mut open(dir)?, form),
        ["apply", dir, form, ops] => {
            let text = match *ops {
                "-" => {
                    let mut s = String::new();
                    std::io::stdin().read_to_string(&mut s).map_err(|e| e.to_string())?;
                    s
                }
                o if o.trim_start().starts_with('[') => o.to_string(),
                file => std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?,
            };
            let ops = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| format!("operations: {e}"))?;
            agent::apply(&mut open(dir)?, form, &ops)
        }
        ["add-form", dir, name] => {
            let mut p = open(dir)?;
            p.add_form(name)?;
            Ok(agent::forms(&p))
        }
        ["startup", dir, name] => {
            let mut p = open(dir)?;
            p.set_startup(name)?;
            Ok(agent::forms(&p))
        }
        ["validate", dir] => {
            let mut p = open(dir)?;
            for f in p.meta.forms.clone() {
                p.load_form(&f)?;
            }
            Ok(json!({"ok": true}))
        }
        ["generate", dir] => open(dir)?.regenerate().map(|w| json!({"written": w})),
        ["generate", dir, "--check"] => {
            let drift = open(dir)?.drift()?;
            if drift.is_empty() { Ok(json!({"ok": true})) } else { Err(format!("drift: {}", drift.join(", "))) }
        }
        ["build", dir] | ["build", dir, "--release"] => cargo(dir, "build", release, &[]),
        ["run", dir, rest @ ..] => {
            let args = rest.iter().position(|x| *x == "--").map_or(&[][..], |i| &rest[i + 1..]);
            cargo(dir, "run", release, args)
        }
        _ => Err(USAGE.into()),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    match a.as_slice() {
        ["doctor"] => print!("{}", tools::doctor()),
        ["help" | "--help" | "-h"] => println!("{USAGE}"),
        _ => match run(&a) {
            Ok(v) => println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default()),
            Err(e) => {
                eprintln!("error: {e}");
                std::process::exit(1);
            }
        },
    }
}

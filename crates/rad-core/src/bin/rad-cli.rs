use rad_core::{project::Project, tools};
use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match a.as_slice() {
        ["doctor"] => {
            print!("{}", tools::doctor());
            Ok(())
        }
        ["new", dir] => {
            let dir = Path::new(dir);
            let name = dir.file_name().and_then(|n| n.to_str()).unwrap_or("app");
            Project::create(dir, name).map(|_| ())
        }
        ["validate", dir] => Project::open(Path::new(dir)).and_then(|mut p| {
            p.meta.forms.clone().iter().try_for_each(|f| p.load_form(f).map(|_| ()))
        }),
        ["generate", dir] => Project::open(Path::new(dir)).and_then(|mut p| p.regenerate()).map(|w| w.iter().for_each(|f| println!("wrote {f}"))),
        ["generate", dir, "--check"] => Project::open(Path::new(dir)).and_then(|mut p| p.drift()).and_then(|d| if d.is_empty() { Ok(()) } else { Err(format!("drift: {}", d.join(", "))) }),
        _ => Err("usage: rad-cli doctor | new <dir> | validate <dir> | generate <dir> [--check]".into()),
    };
    if let Err(e) = result {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

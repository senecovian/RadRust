use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use radrust_core::{Bounds, Control, ControlKind, Error, Project, Result};

pub const FORM_FILE: &str = "main.radform.json";

pub fn create(directory: &Path, name: String) -> Result<()> {
    let package_name = name
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
        .to_ascii_lowercase();
    let package_name = if package_name.is_empty() {
        "rad-form".into()
    } else {
        format!("rad-{package_name}")
    };
    let mut project = Project::new(name);
    project.forms[0].controls.push(Control {
        id: "welcome".into(),
        kind: ControlKind::Label,
        text: "Welcome".into(),
        bounds: Bounds {
            x: 12,
            y: 12,
            width: 110,
            height: 12,
        },
        handler: None,
    });
    project.validate()?;
    let form = serde_json::to_string_pretty(&project)? + "\n";
    let manifest = include_str!("../templates/Cargo.toml.in").replace("@PACKAGE@", &package_name);
    let files = [
        ("Cargo.toml", manifest.as_str()),
        (FORM_FILE, form.as_str()),
        ("src/main.rs", include_str!("../templates/main.rs")),
    ];

    fs::create_dir_all(directory).map_err(|source| io_error(directory.into(), source))?;
    let src = directory.join("src");
    let created_src = match fs::create_dir(&src) {
        Ok(()) => true,
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists && src.is_dir() => false,
        Err(error) => return Err(io_error(src, error)),
    };
    let mut created = Vec::new();
    for (name, contents) in files {
        let path = directory.join(name);
        let write = (|| -> std::io::Result<()> {
            let mut file = OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(&path)?;
            created.push(path.clone());
            file.write_all(contents.as_bytes())
        })();
        if let Err(error) = write {
            for file in created.iter().rev() {
                let _ = fs::remove_file(file);
            }
            if created_src {
                let _ = fs::remove_dir(&src);
            }
            return Err(io_error(path, error));
        }
    }
    Ok(())
}

fn io_error(path: PathBuf, source: std::io::Error) -> Error {
    Error::Io { path, source }
}

use std::io;
use std::path::PathBuf;

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=resources/designer.rc");
    println!("cargo:rerun-if-changed=resources/ids.h");
    println!("cargo:rerun-if-changed=resources/designer.manifest");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return Ok(());
    }

    let header = std::fs::read_to_string("resources/ids.h")?;
    let mut constants = String::new();
    for line in header.lines() {
        if let ["#define", name, value] = line.split_whitespace().collect::<Vec<_>>().as_slice() {
            let value: i32 = value.parse().map_err(io::Error::other)?;
            constants.push_str(&format!("pub const {name}: i32 = {value};\n"));
        }
    }
    let output = PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo provides OUT_DIR"));
    std::fs::write(output.join("ids.rs"), constants)?;
    winresource::WindowsResource::new()
        .set_resource_file("resources/designer.rc")
        .add_toolkit_include(true)
        .compile()
}

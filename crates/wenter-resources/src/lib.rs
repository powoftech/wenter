//! For the build scripts of both programs.

use std::env;

/// Compiles a resource script into the program. `description` is what Task
/// Manager calls it.
pub fn embed(script: &str, description: &str) {
    println!("cargo:rerun-if-changed={script}");
    println!("cargo:rerun-if-changed=../../assets");
    println!("cargo:rerun-if-changed=../wenter-resources/version.rc");
    println!("cargo:rerun-if-env-changed=CARGO_PKG_VERSION");
    let part = |name: &str| env::var(name).expect("Cargo sets the version");
    let macros = [
        format!(
            "VERSION_NUMBERS={},{},{},0",
            part("CARGO_PKG_VERSION_MAJOR"),
            part("CARGO_PKG_VERSION_MINOR"),
            part("CARGO_PKG_VERSION_PATCH"),
        ),
        format!("VERSION_TEXT=\"{}\"", part("CARGO_PKG_VERSION")),
        format!("DESCRIPTION=\"{description}\""),
        format!("FILE_NAME=\"{}.exe\"", part("CARGO_PKG_NAME")),
    ];
    embed_resource::compile(script, macros)
        .manifest_optional()
        .expect("the resource compiler should embed the icons");
}

use std::env;

fn main() {
    println!("cargo:rerun-if-changed=../../assets");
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
    ];
    embed_resource::compile("app.rc", macros)
        .manifest_optional()
        .expect("the resource compiler should embed the icons");
}

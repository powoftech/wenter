fn main() {
    println!("cargo:rerun-if-changed=app.manifest");
    wenter_resources::embed("app.rc", "Wenter");
}

fn main() {
    println!("cargo:rerun-if-changed=../../assets");
    embed_resource::compile("app.rc", embed_resource::NONE)
        .manifest_optional()
        .expect("the resource compiler should embed the icons");
}

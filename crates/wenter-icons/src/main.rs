//! Draws the `.ico` files in `assets` from `assets/icon/*.svg`. Run it after
//! changing a drawing: `cargo run -p wenter-icons`

mod ico;

use std::{error::Error, fs, path::Path};

use resvg::{
    tiny_skia::{Pixmap, Transform},
    usvg::{Options, Tree},
};

const SIZES: [u32; 8] = [16, 20, 24, 32, 40, 48, 64, 256];
/// Up to this size the app icon uses its simpler drawing.
const LARGEST_SMALL: u32 = 24;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn main() -> Result<()> {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let drawing = |name: &str| fs::read_to_string(assets.join("icon").join(name));
    let write =
        |name: &str, images: Vec<Pixmap>| fs::write(assets.join(name), ico::encode(&images)?);

    let (large, small) = (drawing("app.svg")?, drawing("app-small.svg")?);
    write(
        "wenter.ico",
        draw(|size| {
            if size <= LARGEST_SMALL {
                &small
            } else {
                &large
            }
        })?,
    )?;
    for (source, target) in [("tray.svg", ""), ("tray-paused.svg", "-paused")] {
        let white = drawing(source)?;
        let black = white.replace("#fff", "#000");
        write(&format!("tray-white{target}.ico"), draw(|_| &white)?)?;
        write(&format!("tray-black{target}.ico"), draw(|_| &black)?)?;
    }
    Ok(())
}

fn draw<'a>(drawing_for: impl Fn(u32) -> &'a str) -> Result<Vec<Pixmap>> {
    SIZES
        .into_iter()
        .map(|size| {
            let tree = Tree::from_str(drawing_for(size), &Options::default())?;
            let mut image = Pixmap::new(size, size).ok_or("empty image")?;
            let scale = size as f32 / tree.size().width();
            resvg::render(
                &tree,
                Transform::from_scale(scale, scale),
                &mut image.as_mut(),
            );
            Ok(image)
        })
        .collect()
}

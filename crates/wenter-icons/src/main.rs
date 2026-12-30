//! Draws the `.ico` files in `assets` from `assets/icon/*.svg`. Run it after
//! changing a drawing: `cargo run -p wenter-icons`

mod ico;

use std::{error::Error, fs, path::Path};

use resvg::{
    tiny_skia::{Pixmap, PremultipliedColorU8, Transform},
    usvg::{Options, Tree},
};

const SIZES: [u32; 8] = [16, 20, 24, 32, 40, 48, 64, 256];
/// Up to this size the icon uses its simpler drawing.
const LARGEST_SMALL: u32 = 24;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn main() -> Result<()> {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let drawing = |name: &str| fs::read_to_string(assets.join("icon").join(name));

    let (large, small) = (drawing("app.svg")?, drawing("app-small.svg")?);
    let mut images = draw(|size| {
        if size <= LARGEST_SMALL {
            &small
        } else {
            &large
        }
    })?;
    fs::write(assets.join("wenter.ico"), ico::encode(&images)?)?;
    images.iter_mut().for_each(turn_gray);
    fs::write(assets.join("wenter-paused.ico"), ico::encode(&images)?)?;
    Ok(())
}

/// How the tray icon looks while Wenter is paused.
fn turn_gray(image: &mut Pixmap) {
    for pixel in image.pixels_mut() {
        let [red, green, blue] = [pixel.red(), pixel.green(), pixel.blue()].map(u32::from);
        // Rec. 709 weights. They add up to one, so the gray never exceeds alpha.
        let gray = ((red * 2126 + green * 7152 + blue * 722) / 10_000) as u8;
        if let Some(color) = PremultipliedColorU8::from_rgba(gray, gray, gray, pixel.alpha()) {
            *pixel = color;
        }
    }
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

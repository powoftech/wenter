//! The `.ico` container.

use std::io;

use resvg::tiny_skia::Pixmap;

const HEADER: usize = 6;
const ENTRY: usize = 16;
/// Windows expects large images as PNG and reads small ones fastest as bitmaps.
const PNG_FROM: u32 = 256;

pub fn encode(images: &[Pixmap]) -> io::Result<Vec<u8>> {
    let mut entries = Vec::new();
    let mut data = Vec::new();
    for image in images {
        let body = if image.width() >= PNG_FROM {
            image.encode_png().map_err(io::Error::other)?
        } else {
            bitmap(image)
        };
        let offset = HEADER + ENTRY * images.len() + data.len();
        // One byte each, where zero stands for 256.
        entries.extend([image.width() as u8, image.height() as u8, 0, 0]);
        entries.extend([1_u16, 32].iter().flat_map(|field| field.to_le_bytes()));
        entries.extend(
            [body.len() as u32, offset as u32]
                .iter()
                .flat_map(|field| field.to_le_bytes()),
        );
        data.extend(body);
    }
    let count = images.len() as u16;
    let mut file: Vec<u8> = [0, 1, count]
        .iter()
        .flat_map(|field| field.to_le_bytes())
        .collect();
    file.extend(entries);
    file.extend(data);
    Ok(file)
}

/// Bottom-up BGRA rows, then an empty mask that alpha makes unnecessary.
fn bitmap(image: &Pixmap) -> Vec<u8> {
    let (width, height) = (image.width(), image.height());
    let mut body = Vec::new();
    // The height counts the picture and the mask.
    body.extend(
        [40, width, height * 2]
            .iter()
            .flat_map(|field| field.to_le_bytes()),
    );
    body.extend([1_u16, 32].iter().flat_map(|field| field.to_le_bytes()));
    body.extend([0; 24]);
    for row in image.pixels().chunks(width as usize).rev() {
        for pixel in row {
            let color = pixel.demultiply();
            body.extend([color.blue(), color.green(), color.red(), color.alpha()]);
        }
    }
    let mask_row = width.div_ceil(32) * 4;
    body.resize(body.len() + (mask_row * height) as usize, 0);
    body
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_point_at_their_images() {
        let images = [16, 256].map(|size| Pixmap::new(size, size).unwrap());
        let file = encode(&images).unwrap();
        let number = |at: usize| u32::from_le_bytes(file[at..at + 4].try_into().unwrap()) as usize;

        assert_eq!(file[..6], [0, 0, 1, 0, 2, 0]);
        assert_eq!((file[6], file[22]), (16, 0));
        let (length, start) = (number(14), number(18));
        assert_eq!((length, start), (40 + 16 * 16 * 4 + 4 * 16, 38));
        assert_eq!(number(34), start + length);
        assert_eq!(&file[number(34)..][1..4], b"PNG");
        assert_eq!(file.len(), number(34) + number(30));
    }
}

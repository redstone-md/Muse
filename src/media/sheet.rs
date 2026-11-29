use image::{DynamicImage, Rgb, RgbImage, imageops};

use super::glyphs::Badge;

const GAP: u32 = 6;
const BACKGROUND: Rgb<u8> = Rgb([28, 28, 30]);
const MISSING: Rgb<u8> = Rgb([60, 60, 64]);

/// Lays images out on a grid with numbered badges. Each image is fitted inside
/// its cell without cropping, so compositions stay readable.
pub struct ContactSheet {
    cell: u32,
    columns: u32,
    badge: Badge,
}

impl ContactSheet {
    pub fn new(cell: u32, columns: u32) -> Self {
        Self { cell: cell.max(64), columns: columns.max(1), badge: Badge::new((cell / 90).max(2)) }
    }

    /// Grid sized for `count` tiles: up to `max_columns` wide, close to square.
    pub fn for_count(count: usize, cell: u32, max_columns: u32) -> Self {
        let cols = ((count as f64 * 1.3).sqrt().ceil() as u32).clamp(1, max_columns);
        Self::new(cell, cols.min(count.max(1) as u32))
    }

    /// `tiles[i]` is drawn with badge `first_number + i`; `None` leaves a grey cell.
    pub fn render(&self, tiles: &[Option<DynamicImage>], first_number: usize) -> RgbImage {
        let count = tiles.len().max(1) as u32;
        let rows = count.div_ceil(self.columns);
        let width = self.columns * self.cell + (self.columns + 1) * GAP;
        let height = rows * self.cell + (rows + 1) * GAP;
        let mut canvas = RgbImage::from_pixel(width, height, BACKGROUND);
        for (i, tile) in tiles.iter().enumerate() {
            let (col, row) = (i as u32 % self.columns, i as u32 / self.columns);
            let x = GAP + col * (self.cell + GAP);
            let y = GAP + row * (self.cell + GAP);
            match tile {
                Some(img) => self.place(&mut canvas, img, x, y),
                None => imageops::replace(
                    &mut canvas,
                    &RgbImage::from_pixel(self.cell, self.cell, MISSING),
                    x.into(),
                    y.into(),
                ),
            }
            self.badge.draw(&mut canvas, x + 4, y + 4, first_number + i);
        }
        canvas
    }

    fn place(&self, canvas: &mut RgbImage, img: &DynamicImage, x: u32, y: u32) {
        let fitted = img.thumbnail(self.cell, self.cell).to_rgb8();
        let (w, h) = fitted.dimensions();
        let ox = x + (self.cell - w) / 2;
        let oy = y + (self.cell - h) / 2;
        imageops::replace(canvas, &fitted, ox.into(), oy.into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_fits_all_tiles_and_keeps_missing_cells() {
        let tiles: Vec<Option<DynamicImage>> =
            (0..7).map(|i| (i != 3).then(|| DynamicImage::new_rgb8(400, 200))).collect();
        let sheet = ContactSheet::for_count(tiles.len(), 200, 5);
        let out = sheet.render(&tiles, 1);
        assert_eq!(sheet.columns, 4);
        assert_eq!(out.width(), 4 * 200 + 5 * GAP);
        assert_eq!(out.height(), 2 * 200 + 3 * GAP);
    }
}

use image::{Rgb, RgbImage};

/// 3x5 bitmap digits, one row per u8 (low 3 bits, MSB on the left).
const DIGITS: [[u8; 5]; 10] = [
    [0b111, 0b101, 0b101, 0b101, 0b111],
    [0b010, 0b110, 0b010, 0b010, 0b111],
    [0b111, 0b001, 0b111, 0b100, 0b111],
    [0b111, 0b001, 0b111, 0b001, 0b111],
    [0b101, 0b101, 0b111, 0b001, 0b001],
    [0b111, 0b100, 0b111, 0b001, 0b111],
    [0b111, 0b100, 0b111, 0b101, 0b111],
    [0b111, 0b001, 0b010, 0b010, 0b010],
    [0b111, 0b101, 0b111, 0b101, 0b111],
    [0b111, 0b101, 0b111, 0b001, 0b111],
];

/// Draws a number on a dark badge so tiles can be referred to by index
/// without shipping a font.
pub struct Badge {
    scale: u32,
}

impl Badge {
    pub fn new(scale: u32) -> Self {
        Self { scale: scale.max(1) }
    }

    pub fn draw(&self, canvas: &mut RgbImage, x: u32, y: u32, number: usize) {
        let digits: Vec<usize> = number.to_string().bytes().map(|b| usize::from(b - b'0')).collect();
        let s = self.scale;
        let pad = 2 * s;
        let w = digits.len() as u32 * 4 * s - s + 2 * pad;
        let h = 5 * s + 2 * pad;
        self.fill(canvas, x, y, w, h, Rgb([12, 12, 12]));
        for (i, d) in digits.iter().enumerate() {
            let ox = x + pad + i as u32 * 4 * s;
            for (row, bits) in DIGITS[*d].iter().enumerate() {
                for col in 0..3 {
                    if bits >> (2 - col) & 1 == 1 {
                        self.fill(canvas, ox + col * s, y + pad + row as u32 * s, s, s, Rgb([255, 255, 255]));
                    }
                }
            }
        }
    }

    fn fill(&self, canvas: &mut RgbImage, x: u32, y: u32, w: u32, h: u32, color: Rgb<u8>) {
        for py in y..(y + h).min(canvas.height()) {
            for px in x..(x + w).min(canvas.width()) {
                canvas.put_pixel(px, py, color);
            }
        }
    }
}

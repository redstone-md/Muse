use std::io::Cursor;
use std::path::Path;

use base64::Engine;
use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, GenericImageView};

use crate::error::Result;

const QUALITY: u8 = 84;

/// A JPEG ready to hand to the model inline or write to disk.
pub struct Picture {
    jpeg: Vec<u8>,
    width: u32,
    height: u32,
}

impl Picture {
    /// Encodes `img`, shrinking it so the long side is at most `max_side`.
    pub fn encode(img: &DynamicImage, max_side: u32) -> Result<Self> {
        let (w, h) = img.dimensions();
        let fitted = if w.max(h) > max_side { img.thumbnail(max_side, max_side) } else { img.clone() };
        let rgb = fitted.to_rgb8();
        let mut jpeg = Vec::new();
        JpegEncoder::new_with_quality(Cursor::new(&mut jpeg), QUALITY).encode_image(&rgb)?;
        Ok(Self { jpeg, width: rgb.width(), height: rgb.height() })
    }

    pub fn base64(&self) -> String {
        base64::engine::general_purpose::STANDARD.encode(&self.jpeg)
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, &self.jpeg)?;
        Ok(())
    }

    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }
}

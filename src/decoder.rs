use crate::{
    checksum,
    error::SlaError,
    format::{
        CHECKSUM_LEN, Color, HEADER_LEN, Image, MAGIC, MAX_COLORS, MAX_SIDE, Pixel, VERSION,
    },
};

pub fn decode(bytes: &[u8]) -> Result<Image, SlaError> {
    if bytes.len() < HEADER_LEN + CHECKSUM_LEN {
        return Err(SlaError::UnexpectedLength {
            expected: HEADER_LEN + CHECKSUM_LEN,
            actual: bytes.len(),
        });
    }

    let magic: [u8; 4] = bytes[0..4].try_into().expect("a fatia possui quatro bytes");
    if magic != MAGIC {
        return Err(SlaError::InvalidMagic(magic));
    }

    let version = bytes[4];
    if version != VERSION {
        return Err(SlaError::UnsupportedVersion(version));
    }

    let width = u16::from_le_bytes([bytes[6], bytes[7]]);
    let height = u16::from_le_bytes([bytes[8], bytes[9]]);
    if width == 0 || height == 0 || width > MAX_SIDE || height > MAX_SIDE {
        return Err(SlaError::InvalidDimensions { width, height });
    }

    let palette_len = u16::from_le_bytes([bytes[10], bytes[11]]);
    if palette_len == 0 || palette_len > MAX_COLORS {
        return Err(SlaError::InvalidPaletteSize(palette_len));
    }

    let palette_bytes = palette_len as usize * 3;
    let pixel_count = width as usize * height as usize;
    let expected_len = HEADER_LEN + palette_bytes + pixel_count + CHECKSUM_LEN;
    if bytes.len() != expected_len {
        return Err(SlaError::UnexpectedLength { expected: expected_len, actual: bytes.len() });
    }

    let data_end = bytes.len() - CHECKSUM_LEN;
    let expected_checksum = u32::from_le_bytes(
        bytes[data_end..].try_into().expect("a fatia possui quatro bytes"),
    );
    let actual_checksum = checksum::calculate(&bytes[..data_end]);
    if expected_checksum != actual_checksum {
        return Err(SlaError::ChecksumMismatch {
            expected: expected_checksum,
            actual: actual_checksum,
        });
    }

    let mut palette = Vec::with_capacity(palette_len as usize);
    for chunk in bytes[HEADER_LEN..HEADER_LEN + palette_bytes].chunks_exact(3) {
        palette.push(Color::new(chunk[0], chunk[1], chunk[2]));
    }

    let pixels_start = HEADER_LEN + palette_bytes;
    let mut pixels = Vec::with_capacity(pixel_count);
    for &index in &bytes[pixels_start..data_end] {
        if index as usize >= palette.len() {
            return Err(SlaError::InvalidPixelIndex { index, palette_len: palette.len() });
        }
        pixels.push(Pixel(index));
    }

    Ok(Image::new(width, height, palette, pixels))
}


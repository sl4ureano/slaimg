use crate::{
    checksum,
    error::SlaError,
    format::{CHECKSUM_LEN, HEADER_LEN, Image, MAGIC, MAX_COLORS, MAX_SIDE, VERSION},
};

pub fn encode(image: &Image) -> Result<Vec<u8>, SlaError> {
    validate(image)?;

    let pixel_count = image.width as usize * image.height as usize;
    let palette_bytes = image.palette.len() * 3;
    let capacity = HEADER_LEN + palette_bytes + pixel_count + CHECKSUM_LEN;
    let mut output = Vec::with_capacity(capacity);

    output.extend_from_slice(&MAGIC);
    output.push(VERSION);
    output.push(0);
    output.extend_from_slice(&image.width.to_le_bytes());
    output.extend_from_slice(&image.height.to_le_bytes());
    output.extend_from_slice(&(image.palette.len() as u16).to_le_bytes());
    output.extend_from_slice(&[0; 4]);

    for color in &image.palette {
        output.extend_from_slice(&[color.red, color.green, color.blue]);
    }

    output.extend(image.pixels.iter().map(|pixel| pixel.0));

    let checksum = checksum::calculate(&output);
    output.extend_from_slice(&checksum.to_le_bytes());
    Ok(output)
}

fn validate(image: &Image) -> Result<(), SlaError> {
    if image.width == 0 || image.height == 0 || image.width > MAX_SIDE || image.height > MAX_SIDE {
        return Err(SlaError::InvalidDimensions { width: image.width, height: image.height });
    }

    let palette_len = image.palette.len();
    if palette_len == 0 || palette_len > MAX_COLORS as usize {
        return Err(SlaError::InvalidPaletteSize(palette_len as u16));
    }

    let expected = image.width as usize * image.height as usize;
    if image.pixels.len() != expected {
        return Err(SlaError::UnexpectedLength { expected, actual: image.pixels.len() });
    }

    for pixel in &image.pixels {
        if pixel.0 as usize >= palette_len {
            return Err(SlaError::InvalidPixelIndex { index: pixel.0, palette_len });
        }
    }

    Ok(())
}


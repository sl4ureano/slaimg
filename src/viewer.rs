use minifb::{Key, ScaleMode, Window, WindowOptions};
use slaimg::{Image, SlaError};

pub fn show(image: &Image) -> Result<(), SlaError> {
    let width = image.width as usize;
    let height = image.height as usize;
    let buffer: Vec<u32> = image
        .pixels
        .iter()
        .map(|pixel| image.palette[pixel.0 as usize].to_u32())
        .collect();

    let mut window = Window::new(
        "Visualizador SLAIMG — ESC para sair",
        width.max(320),
        height.max(240),
        WindowOptions {
            resize: true,
            scale_mode: ScaleMode::AspectRatioStretch,
            ..WindowOptions::default()
        },
    )
    .map_err(|error| std::io::Error::other(error.to_string()))?;

    while window.is_open() && !window.is_key_down(Key::Escape) {
        window
            .update_with_buffer(&buffer, width, height)
            .map_err(|error| std::io::Error::other(error.to_string()))?;
    }

    Ok(())
}


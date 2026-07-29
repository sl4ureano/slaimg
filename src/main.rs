mod viewer;

use std::{env, fs, path::Path};

use slaimg::{Color, Image, Pixel, SlaError, decode, encode};

fn main() -> Result<(), SlaError> {
    let arguments: Vec<String> = env::args().collect();
    match arguments.get(1).map(String::as_str) {
        Some("create") => {
            let path = arguments.get(2).map(String::as_str).unwrap_or("example.slaimg");
            let image = create_example();
            fs::write(path, encode(&image)?)?;
            println!("Arquivo criado em {path}");
        }
        Some("info") => {
            let path = required_path(&arguments)?;
            let image = decode(&fs::read(path)?)?;
            println!(
                "{}: {}x{} pixels, {} cores",
                path.display(),
                image.width,
                image.height,
                image.palette.len()
            );
        }
        Some("view") => {
            let path = required_path(&arguments)?;
            let image = decode(&fs::read(path)?)?;
            viewer::show(&image)?;
        }
        _ => print_help(),
    }
    Ok(())
}

fn required_path(arguments: &[String]) -> Result<&Path, SlaError> {
    arguments
        .get(2)
        .map(Path::new)
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "informe o arquivo"))
        .map_err(SlaError::from)
}

fn create_example() -> Image {
    let width = 64;
    let height = 64;
    let palette = vec![
        Color::new(8, 12, 14),
        Color::new(237, 107, 50),
        Color::new(128, 203, 208),
        Color::new(241, 235, 224),
    ];

    let mut pixels = Vec::with_capacity(width as usize * height as usize);
    for y in 0..height {
        for x in 0..width {
            let index = if x == y || x + y == width - 1 {
                3
            } else if (16..48).contains(&x) && (16..48).contains(&y) {
                1
            } else if (x / 8 + y / 8) % 2 == 0 {
                2
            } else {
                0
            };
            pixels.push(Pixel(index));
        }
    }

    Image::new(width, height, palette, pixels)
}

fn print_help() {
    println!("SLAIMG — formato de imagem didático");
    println!("  cargo run -- create [arquivo.slaimg]");
    println!("  cargo run -- info <arquivo.slaimg>");
    println!("  cargo run -- view <arquivo.slaimg>");
}


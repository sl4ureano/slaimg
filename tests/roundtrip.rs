use slaimg::{Color, Image, Pixel, decode, encode};

#[test]
fn encodes_and_decodes_the_same_image() {
    let image = Image::new(
        2,
        2,
        vec![Color::new(0, 0, 0), Color::new(255, 255, 255)],
        vec![Pixel(0), Pixel(1), Pixel(1), Pixel(0)],
    );

    let bytes = encode(&image).expect("a imagem válida deve ser codificada");
    let decoded = decode(&bytes).expect("o arquivo gerado deve ser decodificado");
    assert_eq!(decoded, image);
}

#[test]
fn rejects_a_file_with_the_wrong_magic() {
    let image = Image::new(1, 1, vec![Color::new(0, 0, 0)], vec![Pixel(0)]);
    let mut bytes = encode(&image).unwrap();
    bytes[0] = b'X';
    assert!(decode(&bytes).is_err());
}


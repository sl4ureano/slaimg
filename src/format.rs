pub const MAGIC: [u8; 4] = *b"SLAI";
pub const VERSION: u8 = 1;
pub const HEADER_LEN: usize = 16;
pub const CHECKSUM_LEN: usize = 4;
pub const MAX_SIDE: u16 = 4096;
pub const MAX_COLORS: u16 = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

impl Color {
    pub const fn new(red: u8, green: u8, blue: u8) -> Self {
        Self { red, green, blue }
    }

    pub const fn to_u32(self) -> u32 {
        ((self.red as u32) << 16) | ((self.green as u32) << 8) | self.blue as u32
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pixel(pub u8);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    pub width: u16,
    pub height: u16,
    pub palette: Vec<Color>,
    pub pixels: Vec<Pixel>,
}

impl Image {
    pub fn new(
        width: u16,
        height: u16,
        palette: Vec<Color>,
        pixels: Vec<Pixel>,
    ) -> Self {
        Self { width, height, palette, pixels }
    }
}


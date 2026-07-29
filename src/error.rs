use std::{fmt, io};

#[derive(Debug)]
pub enum SlaError {
    Io(io::Error),
    InvalidMagic([u8; 4]),
    UnsupportedVersion(u8),
    InvalidDimensions { width: u16, height: u16 },
    InvalidPaletteSize(u16),
    InvalidPixelIndex { index: u8, palette_len: usize },
    UnexpectedLength { expected: usize, actual: usize },
    ChecksumMismatch { expected: u32, actual: u32 },
}

impl fmt::Display for SlaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "erro de entrada ou saída: {error}"),
            Self::InvalidMagic(found) => write!(f, "assinatura inválida: {found:02X?}"),
            Self::UnsupportedVersion(version) => write!(f, "versão {version} não suportada"),
            Self::InvalidDimensions { width, height } => {
                write!(f, "dimensões inválidas: {width}x{height}")
            }
            Self::InvalidPaletteSize(size) => write!(f, "paleta inválida: {size} cores"),
            Self::InvalidPixelIndex { index, palette_len } => {
                write!(f, "pixel aponta para a cor {index}, mas a paleta possui {palette_len} cores")
            }
            Self::UnexpectedLength { expected, actual } => {
                write!(f, "tamanho inválido: esperado {expected}, recebido {actual}")
            }
            Self::ChecksumMismatch { expected, actual } => {
                write!(f, "checksum inválido: esperado {expected:08X}, calculado {actual:08X}")
            }
        }
    }
}

impl std::error::Error for SlaError {}

impl From<io::Error> for SlaError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}


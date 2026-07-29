pub mod checksum;
pub mod decoder;
pub mod encoder;
pub mod error;
pub mod format;

pub use decoder::decode;
pub use encoder::encode;
pub use error::SlaError;
pub use format::{Color, Image, Pixel};


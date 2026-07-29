pub fn calculate(bytes: &[u8]) -> u32 {
    crc32fast::hash(bytes)
}


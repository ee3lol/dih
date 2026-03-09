pub const MAGIC_HEADER: [u8; 4] = *b"DIH1";
pub const VERSION: u8 = 1;
pub const FLAGS: u8 = 0;
pub const DEFAULT_CHUNK_SIZE: usize = 1024 * 1024;
#[derive(Debug, Clone)]
pub struct ChunkEntry {
    pub offset: u64,
    pub compressed_size: u32,
    pub decompressed_size: u32,
}

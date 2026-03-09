pub mod chunking;
pub mod decoder;
pub mod dictionary;
pub mod encoder;
pub mod entropy;
pub mod format;
pub use chunking::compress_parallel as compress;
pub use chunking::decompress_parallel as decompress;

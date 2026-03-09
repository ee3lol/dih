use std::time::Instant;
use dih::{compress, decompress};
fn main() {
    let size = 10 * 1024 * 1024;
    let mut data = vec![0u8; size];
    for i in 0..size {
        data[i] = (i % 256) as u8;
    }
    println!("Benchmarking dih compression...");
    println!("Data size: {} bytes", size);
    let start = Instant::now();
    let compressed = compress(&data);
    let comp_time = start.elapsed();
    println!("Compression time: {:?}", comp_time);
    println!("Compressed size: {} bytes ({:.2}%)", compressed.len(), (compressed.len() as f64 / size as f64) * 100.0);
    let start2 = Instant::now();
    let decompressed = decompress(&compressed);
    let decomp_time = start2.elapsed();
    println!("Decompression time: {:?}", decomp_time);
    assert_eq!(data, decompressed, "Decompressed data does not match original!");
    println!("Verification passed.");
}

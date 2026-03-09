use std::env;
use std::fs::File;
use std::io::{Read, Write};
use std::time::Instant;
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 4 {
        eprintln!("Usage: dih <compress|decompress> <input> <output>");
        std::process::exit(1);
    }
    let mode = &args[1];
    let input_path = &args[2];
    let output_path = &args[3];
    let mut input_file = File::open(input_path).expect("Failed to open input file");
    let mut data = Vec::new();
    input_file.read_to_end(&mut data).expect("Failed to read input file");
    let start_time = Instant::now();
    let result = if mode == "compress" {
        println!("Compressing {} bytes...", data.len());
        dih::compress(&data)
    } else if mode == "decompress" {
        println!("Decompressing {} bytes...", data.len());
        dih::decompress(&data)
    } else {
        eprintln!("Unknown mode: {}", mode);
        std::process::exit(1);
    };
    let elapsed = start_time.elapsed();
    let mut output_file = File::create(output_path).expect("Failed to create output file");
    output_file.write_all(&result).expect("Failed to write output file");
    println!("Finished in {:?}", elapsed);
    if mode == "compress" {
        println!("Original size: {} bytes", data.len());
        println!("Compressed size: {} bytes", result.len());
        let ratio = (result.len() as f64 / data.len() as f64) * 100.0;
        println!("Compression ratio: {:.2}%", ratio);
    }
}

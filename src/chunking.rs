use std::thread;
use crate::format::*;
use crate::encoder::compress_chunk;
use crate::decoder::decompress_chunk;
pub fn compress_parallel(data: &[u8]) -> Vec<u8> {
    if data.is_empty() {
        return create_archive(vec![]);
    }
    let chunks: Vec<&[u8]> = data.chunks(DEFAULT_CHUNK_SIZE).collect();
    let num_chunks = chunks.len();
    let num_threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    let chunk_batches: Vec<Vec<(usize, &[u8])>> = {
        let mut batches = vec![Vec::new(); num_threads];
        for (i, chunk) in chunks.into_iter().enumerate() {
            batches[i % num_threads].push((i, chunk));
        }
        batches
    };
    let mut chunk_results = vec![Vec::new(); num_chunks];
    thread::scope(|s| {
        let mut handles = Vec::new();
        for batch in chunk_batches {
            let handle = s.spawn(move || {
                let mut results = Vec::new();
                for (i, data_chunk) in batch {
                    let compressed = compress_chunk(data_chunk);
                    results.push((i, compressed));
                }
                results
            });
            handles.push(handle);
        }
        for handle in handles {
            let res = handle.join().unwrap();
            for (i, c) in res {
                chunk_results[i] = c;
            }
        }
    });
    create_archive(chunk_results)
}
fn create_archive(compressed_chunks: Vec<Vec<u8>>) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&MAGIC_HEADER);
    out.push(VERSION);
    out.push(FLAGS);
    let chunk_count = compressed_chunks.len() as u32;
    out.extend_from_slice(&chunk_count.to_le_bytes());
    let table_size = chunk_count * (8 + 4);
    let mut current_offset = out.len() as u64 + table_size as u64;
    for chunk in &compressed_chunks {
        out.extend_from_slice(&current_offset.to_le_bytes());
        out.extend_from_slice(&(chunk.len() as u32).to_le_bytes());
        current_offset += chunk.len() as u64;
    }
    for chunk in compressed_chunks {
        out.extend_from_slice(&chunk);
    }
    out
}
pub fn decompress_parallel(data: &[u8]) -> Vec<u8> {
    if data.len() < 10 {
        return vec![];
    }
    let mut magic = [0u8; 4];
    magic.copy_from_slice(&data[0..4]);
    if magic != MAGIC_HEADER {
        panic!("Invalid file format");
    }
    let chunk_count_bytes: [u8; 4] = data[6..10].try_into().unwrap();
    let chunk_count = u32::from_le_bytes(chunk_count_bytes);
    if chunk_count == 0 { return vec![]; }
    let mut pos = 10;
    let mut compressed_chunks = Vec::new();
    for _ in 0..chunk_count {
        let offset = u64::from_le_bytes(data[pos..pos+8].try_into().unwrap()) as usize;
        let size = u32::from_le_bytes(data[pos+8..pos+12].try_into().unwrap()) as usize;
        pos += 12;
        compressed_chunks.push(&data[offset..offset+size]);
    }
    let num_threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    let mut batches: Vec<Vec<(usize, &[u8])>> = vec![Vec::new(); num_threads];
    for (i, chunk) in compressed_chunks.into_iter().enumerate() {
        batches[i % num_threads].push((i, chunk));
    }
    let mut chunk_results = vec![Vec::new(); chunk_count as usize];
    thread::scope(|s| {
        let mut handles = Vec::new();
        for batch in batches {
            let handle = s.spawn(move || {
                let mut results = Vec::new();
                for (i, chunk) in batch {
                    let decompressed = decompress_chunk(chunk).expect("Corrupt chunk");
                    results.push((i, decompressed));
                }
                results
            });
            handles.push(handle);
        }
        for handle in handles {
            let res = handle.join().unwrap();
            for (i, dec) in res {
                chunk_results[i] = dec;
            }
        }
    });
    let mut final_out = Vec::new();
    for chunk in chunk_results {
        final_out.extend(chunk);
    }
    final_out
}

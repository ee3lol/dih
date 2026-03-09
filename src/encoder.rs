use crate::dictionary::{Token, encode_chunk};
use crate::entropy::{HuffmanTree, BitWriter};
pub fn compress_chunk(data: &[u8]) -> Vec<u8> {
    if data.is_empty() { return vec![]; }
    let tokens = encode_chunk(data);
    let mut freqs = [0u32; 512];
    for token in &tokens {
        match token {
            Token::Literal(b) => freqs[*b as usize] += 1,
            Token::Match { length, .. } => freqs[256 + *length as usize] += 1,
        }
    }
    freqs[511] = 1;
    let tree = HuffmanTree::build(&freqs);
    let mut writer = BitWriter::new();
    writer.write_bits(data.len() as u32, 32);
    for i in 0..512 {
        writer.write_bits(tree.lengths[i] as u32, 6);
    }
    for token in &tokens {
        let (symbol, extra_dist) = match token {
            Token::Literal(b) => (*b as usize, None),
            Token::Match { distance, length } => (256 + *length as usize, Some(*distance)),
        };
        let len = tree.lengths[symbol];
        writer.write_bits(tree.codes[symbol], len);
        if let Some(dist) = extra_dist {
            writer.write_bits(dist as u32, 16);
        }
    }
    let eof_len = tree.lengths[511];
    writer.write_bits(tree.codes[511], eof_len);
    writer.finish()
}

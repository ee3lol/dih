use crate::entropy::BitReader;
#[derive(Clone, Default)]
struct DecodingNode {
    left: usize,
    right: usize,
    symbol: Option<u16>,
}
pub fn decompress_chunk(compressed: &[u8]) -> Result<Vec<u8>, &'static str> {
    if compressed.is_empty() { return Ok(vec![]); }
    let mut reader = BitReader::new(compressed);
    let original_size = reader.read_bits(32) as usize;
    let mut lengths = [0u8; 512];
    for i in 0..512 {
        lengths[i] = reader.read_bits(6) as u8;
    }
    let mut codes = [0u32; 512];
    crate::entropy::HuffmanTree::compute_codes(&lengths, &mut codes);
    let mut tree_nodes = vec![DecodingNode::default()];
    for i in 0..512 {
        let len = lengths[i];
        if len > 0 {
            let code = codes[i];
            let mut curr = 0;
            for b in (0..len).rev() {
                let bit = (code >> b) & 1;
                if bit == 0 {
                    if tree_nodes[curr].left == 0 {
                        tree_nodes.push(DecodingNode::default());
                        tree_nodes[curr].left = tree_nodes.len() - 1;
                    }
                    curr = tree_nodes[curr].left;
                } else {
                    if tree_nodes[curr].right == 0 {
                        tree_nodes.push(DecodingNode::default());
                        tree_nodes[curr].right = tree_nodes.len() - 1;
                    }
                    curr = tree_nodes[curr].right;
                }
            }
            tree_nodes[curr].symbol = Some(i as u16);
        }
    }
    let mut output = Vec::with_capacity(original_size);
    loop {
        let mut curr = 0;
        while tree_nodes[curr].symbol.is_none() {
            let bit = reader.read_bits(1);
            if bit == 0 {
                curr = tree_nodes[curr].left;
            } else {
                curr = tree_nodes[curr].right;
            }
            if curr == 0 {
                return Err("Invalid Huffman bitstream");
            }
        }
        let symbol = tree_nodes[curr].symbol.unwrap();
        if symbol == 511 { break; }
        if symbol < 256 {
            output.push(symbol as u8);
        } else {
            let length = symbol - 256;
            let distance = reader.read_bits(16) as u16;
            let out_len = output.len();
            if distance as usize > out_len {
                return Err("LZ Match distance out of bounds");
            }
            let start = out_len - distance as usize;
            for i in 0..length as usize {
                output.push(output[start + i]);
            }
        }
    }
    Ok(output)
}

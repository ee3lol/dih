use std::collections::BinaryHeap;
#[derive(Clone, Copy, Eq, PartialEq)]
struct State {
    weight: u32,
    node: usize,
}
impl Ord for State {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.weight.cmp(&self.weight)
    }
}
impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
#[derive(Clone)]
pub struct HuffmanTree {
    pub lengths: [u8; 512],
    pub codes: [u32; 512],
}
impl HuffmanTree {
    pub fn build(freqs: &[u32; 512]) -> Self {
        let mut scaled_freqs = *freqs;
        let mut lengths = [0u8; 512];
        let mut codes = [0u32; 512];
        for _attempt in 0..20 {
            if Self::try_build(&scaled_freqs, &mut lengths) {
                break;
            }
            for i in 0..512 {
                scaled_freqs[i] /= 2;
                if scaled_freqs[i] == 0 && freqs[i] > 0 {
                    scaled_freqs[i] = 1;
                }
            }
        }
        Self::compute_codes(&lengths, &mut codes);
        Self { lengths, codes }
    }
    fn try_build(freqs: &[u32; 512], lengths: &mut [u8; 512]) -> bool {
        let mut heap = BinaryHeap::new();
        let mut left_child = vec![0usize; 1024];
        let mut right_child = vec![0usize; 1024];
        let mut num_nodes = 512;
        let mut active_symbols = 0;
        for i in 0..512 {
            if freqs[i] > 0 {
                heap.push(State { weight: freqs[i], node: i });
                active_symbols += 1;
            } else {
                lengths[i] = 0;
            }
        }
        if active_symbols == 0 {
            return true;
        }
        if active_symbols == 1 {
            let state = heap.pop().unwrap();
            lengths[state.node] = 1;
            return true;
        }
        while heap.len() > 1 {
            let left = heap.pop().unwrap();
            let right = heap.pop().unwrap();
            let n = num_nodes;
            num_nodes += 1;
            left_child[n] = left.node;
            right_child[n] = right.node;
            heap.push(State { weight: left.weight + right.weight, node: n });
        }
        let root = heap.pop().unwrap().node;
        let mut stack = vec![(root, 0)];
        while let Some((node, depth)) = stack.pop() {
            if depth > 32 { return false; }
            if node < 512 {
                lengths[node] = depth as u8;
            } else {
                stack.push((left_child[node], depth + 1));
                stack.push((right_child[node], depth + 1));
            }
        }
        true
    }
    pub fn compute_codes(lengths: &[u8; 512], codes: &mut [u32; 512]) {
        let mut bl_count = [0u16; 33];
        for &l in lengths.iter() {
            if l > 0 {
                bl_count[l as usize] += 1;
            }
        }
        let mut next_code = [0u32; 33];
        let mut code = 0;
        for bits in 1..=32 {
            code = (code + bl_count[bits - 1] as u32) << 1;
            next_code[bits] = code;
        }
        for i in 0..512 {
            let len = lengths[i];
            if len > 0 {
                codes[i] = next_code[len as usize];
                next_code[len as usize] += 1;
            }
        }
    }
}
pub struct BitWriter {
    pub buffer: Vec<u8>,
    accumulator: u64,
    bits_in_accumulator: u8,
}
impl BitWriter {
    pub fn new() -> Self {
        Self { buffer: Vec::new(), accumulator: 0, bits_in_accumulator: 0 }
    }
    pub fn write_bits(&mut self, value: u32, num_bits: u8) {
        if num_bits == 0 { return; }
        self.accumulator |= (value as u64) << (64 - self.bits_in_accumulator - num_bits);
        self.bits_in_accumulator += num_bits;
        while self.bits_in_accumulator >= 8 {
            self.buffer.push((self.accumulator >> 56) as u8);
            self.accumulator <<= 8;
            self.bits_in_accumulator -= 8;
        }
    }
    pub fn finish(mut self) -> Vec<u8> {
        if self.bits_in_accumulator > 0 {
            self.buffer.push((self.accumulator >> 56) as u8);
        }
        self.buffer
    }
}
pub struct BitReader<'a> {
    data: &'a [u8],
    pos: usize,
    accumulator: u64,
    bits_in_accumulator: u8,
}
impl<'a> BitReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        let mut reader = Self { data, pos: 0, accumulator: 0, bits_in_accumulator: 0 };
        reader.fill();
        reader
    }
    fn fill(&mut self) {
        while self.bits_in_accumulator <= 56 && self.pos < self.data.len() {
            self.accumulator |= (self.data[self.pos] as u64) << (56 - self.bits_in_accumulator);
            self.bits_in_accumulator += 8;
            self.pos += 1;
        }
    }
    pub fn read_bits(&mut self, num_bits: u8) -> u32 {
        if num_bits == 0 { return 0; }
        if self.bits_in_accumulator < num_bits {
            self.fill();
        }
        let value = (self.accumulator >> (64 - num_bits)) as u32;
        self.accumulator <<= num_bits;
        self.bits_in_accumulator -= num_bits;
        value
    }
    pub fn peek_bits(&mut self, num_bits: u8) -> u32 {
        if self.bits_in_accumulator < num_bits {
            self.fill();
        }
        (self.accumulator >> (64 - num_bits)) as u32
    }
    pub fn drop_bits(&mut self, num_bits: u8) {
        if self.bits_in_accumulator < num_bits {
            self.fill();
        }
        self.accumulator <<= num_bits;
        self.bits_in_accumulator -= num_bits;
    }
}

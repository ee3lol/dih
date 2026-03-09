#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Token {
    Literal(u8),
    Match { distance: u16, length: u8 },
}
const MIN_MATCH: usize = 4;
const HASH_SIZE: usize = 65536;
const WINDOW_SIZE: usize = 65000;
#[inline(always)]
fn hash_bytes(val: u32) -> usize {
    ((val.wrapping_mul(0x9E3779B9u32)) >> 16) as usize
}
pub fn encode_chunk(data: &[u8]) -> Vec<Token> {
    let mut tokens = Vec::with_capacity(data.len() / 2);
    let mut hash_table = vec![0u32; HASH_SIZE];
    let mut pos = 0;
    while pos < data.len() {
        if pos + MIN_MATCH > data.len() {
            tokens.push(Token::Literal(data[pos]));
            pos += 1;
            continue;
        }
        let val = u32::from_le_bytes(data[pos..pos+4].try_into().unwrap());
        let h = hash_bytes(val);
        let old_pos = hash_table[h] as usize;
        hash_table[h] = pos as u32;
        let mut matched = false;
        if old_pos != 0 && old_pos < pos && (pos - old_pos) <= WINDOW_SIZE {
            let mut match_len = 0;
            while match_len < 254 && pos + match_len < data.len() {
                if data[old_pos + match_len] == data[pos + match_len] {
                    match_len += 1;
                } else {
                    break;
                }
            }
            if match_len >= MIN_MATCH {
                tokens.push(Token::Match {
                    distance: (pos - old_pos) as u16,
                    length: match_len as u8,
                });
                pos += match_len;
                matched = true;
            }
        }
        if !matched {
            tokens.push(Token::Literal(data[pos]));
            pos += 1;
        }
    }
    tokens
}

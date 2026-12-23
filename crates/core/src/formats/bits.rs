//! Bit reader and Huffman tables of the Lingvo LSD format.
//!
//! The format was worked out by the authors of lsd2dsl (MIT licence, see
//! THIRD_PARTY.md); this is a Rust port of their decoder.

use crate::{bad, ReadAt, Result};

pub struct BitReader<'a> {
    src: &'a dyn ReadAt,
    buf: Vec<u8>,
    buf_at: u64,
    pos: u64,
    bit: u32,
    cur: u8,
    xor: Option<u8>,
}

#[rustfmt::skip]
const XOR: [u8; 256] = [
    0x9C, 0xDF, 0x9B, 0xF3, 0xBE, 0x3A, 0x83, 0xD8,
    0xC9, 0xF5, 0x50, 0x98, 0x35, 0x4E, 0x7F, 0xBB,
    0x89, 0xC7, 0xE9, 0x6B, 0xC4, 0xC8, 0x4F, 0x85,
    0x1A, 0x10, 0x43, 0x66, 0x65, 0x57, 0x55, 0x54,
    0xB4, 0xFF, 0xD7, 0x17, 0x06, 0x31, 0xAC, 0x4B,
    0x42, 0x53, 0x5A, 0x46, 0xC5, 0xF8, 0xCA, 0x5E,
    0x18, 0x38, 0x5D, 0x91, 0xAA, 0xA5, 0x58, 0x23,
    0x67, 0xBF, 0x30, 0x3C, 0x8C, 0xCF, 0xD5, 0xA8,
    0x20, 0xEE, 0x0B, 0x8E, 0xA6, 0x5B, 0x49, 0x3F,
    0xC0, 0xF4, 0x13, 0x80, 0xCB, 0x7B, 0xA7, 0x1D,
    0x81, 0x8B, 0x01, 0xDD, 0xE3, 0x4C, 0x9A, 0xCE,
    0x40, 0x72, 0xDE, 0x0F, 0x26, 0xBD, 0x3B, 0xA3,
    0x05, 0x37, 0xE1, 0x5F, 0x9D, 0x1E, 0xCD, 0x69,
    0x6E, 0xAB, 0x6D, 0x6C, 0xC3, 0x71, 0x1F, 0xA9,
    0x84, 0x63, 0x45, 0x76, 0x25, 0x70, 0xD6, 0x8F,
    0xFD, 0x04, 0x2E, 0x2A, 0x22, 0xF0, 0xB8, 0xF2,
    0xB6, 0xD0, 0xDA, 0x62, 0x75, 0xB7, 0x77, 0x34,
    0xA2, 0x41, 0xB9, 0xB1, 0x74, 0xE4, 0x95, 0x1B,
    0x3E, 0xE7, 0x00, 0xBC, 0x93, 0x7A, 0xE8, 0x86,
    0x59, 0xA0, 0x92, 0x11, 0xF7, 0xFE, 0x03, 0x2F,
    0x28, 0xFA, 0x27, 0x02, 0xE5, 0x39, 0x21, 0x96,
    0x33, 0xD1, 0xB2, 0x7C, 0xB3, 0x73, 0xC6, 0xE6,
    0xA1, 0x52, 0xFB, 0xD4, 0x9E, 0xB0, 0xE2, 0x16,
    0x97, 0x08, 0xF6, 0x4A, 0x78, 0x29, 0x14, 0x12,
    0x4D, 0xC1, 0x99, 0xBA, 0x0D, 0x3D, 0xEF, 0x19,
    0xAF, 0xF9, 0x6F, 0x0A, 0x6A, 0x47, 0x36, 0x82,
    0x07, 0x9F, 0x7D, 0xA4, 0xEA, 0x44, 0x09, 0x5C,
    0x8D, 0xCC, 0x87, 0x88, 0x2D, 0x8A, 0xEB, 0x2C,
    0xB5, 0xE0, 0x32, 0xAD, 0xD3, 0x61, 0xAE, 0x15,
    0x60, 0xF1, 0x48, 0x0E, 0x7E, 0x94, 0x51, 0x0C,
    0xEC, 0xDB, 0xD2, 0x64, 0xDC, 0xFC, 0xC2, 0x56,
    0x24, 0xED, 0x2B, 0xD9, 0x1C, 0x68, 0x90, 0x79,
];

impl<'a> BitReader<'a> {
    pub fn new(src: &'a dyn ReadAt, pos: u64) -> Self {
        BitReader { src, buf: Vec::new(), buf_at: 0, pos, bit: 0, cur: 0, xor: None }
    }

    /// Everything after this point is scrambled (Lingvo x5 system dictionaries).
    pub fn scrambled(mut self) -> Self {
        self.xor = Some(0x7f);
        self
    }

    pub fn align(&mut self) {
        self.bit = 0;
    }

    pub fn byte(&mut self) -> Result<u8> {
        let mut i = self.pos.wrapping_sub(self.buf_at) as usize;
        if self.pos < self.buf_at || i >= self.buf.len() {
            let n = self.src.len().saturating_sub(self.pos).min(4096);
            if n == 0 {
                return bad("unexpected end");
            }
            self.buf.resize(n as usize, 0);
            self.src.read_at(self.pos, &mut self.buf)?;
            self.buf_at = self.pos;
            i = 0;
        }
        self.pos += 1;
        let b = self.buf[i];
        Ok(match self.xor {
            Some(key) => {
                self.xor = Some(XOR[b as usize]);
                b ^ key
            }
            None => b,
        })
    }

    pub fn bytes(&mut self, n: usize) -> Result<Vec<u8>> {
        (0..n).map(|_| self.byte()).collect()
    }
    pub fn u16_le(&mut self) -> Result<u16> {
        Ok(u16::from_le_bytes([self.byte()?, self.byte()?]))
    }
    pub fn u32_le(&mut self) -> Result<u32> {
        Ok(self.u16_le()? as u32 | (self.u16_le()? as u32) << 16)
    }

    pub fn bits(&mut self, n: u32) -> Result<u32> {
        let mut v = 0;
        for _ in 0..n {
            if self.bit == 0 {
                self.cur = self.byte()?;
            }
            v = v << 1 | (self.cur >> (7 - self.bit) & 1) as u32;
            self.bit = (self.bit + 1) % 8;
        }
        Ok(v)
    }

    /// UTF-16 units, low byte first.
    pub fn text(&mut self, n: usize) -> Result<Vec<u16>> {
        (0..n).map(|_| self.u16_le()).collect()
    }

    pub fn symbols(&mut self) -> Result<Vec<u32>> {
        let n = self.bits(32)?;
        let width = self.bits(8)?;
        if n > 0x20000 || width > 32 {
            return bad("symbol table");
        }
        (0..n).map(|_| self.bits(width)).collect()
    }

    pub fn reference(&mut self, max: u32) -> Result<u32> {
        let code = self.bits(2)?;
        if code == 3 {
            return self.bits(32);
        }
        let n = bit_len(max).saturating_sub(2);
        Ok(code << n | self.bits(n)?)
    }
}

pub fn bit_len(n: u32) -> u32 {
    (32 - n.leading_zeros()).max(1)
}

/// A Huffman tree stored as code lengths. Children: 0 is empty, positive is
/// node + 1, negative is -1 - symbol.
#[derive(Default)]
pub struct Huffman {
    nodes: Vec<[i32; 2]>,
}

impl Huffman {
    pub fn read(r: &mut BitReader) -> Result<Self> {
        let count = r.bits(32)?;
        let len_bits = r.bits(8)?;
        if count > 0x20000 || len_bits > 32 {
            return bad("code table");
        }
        let idx_bits = bit_len(count);
        let mut t = Huffman { nodes: vec![[0, 0]] };
        for _ in 0..count {
            let sym = r.bits(idx_bits)?;
            let len = r.bits(len_bits)?;
            if len == 0 || len > 64 || !t.place(sym, 0, len) {
                return bad("code table");
            }
        }
        Ok(t)
    }

    /// Puts the symbol at the leftmost free place of the given depth.
    fn place(&mut self, sym: u32, node: usize, len: u32) -> bool {
        for side in 0..2 {
            let child = self.nodes[node][side];
            if len == 1 {
                if child == 0 {
                    self.nodes[node][side] = -1 - sym as i32;
                    return true;
                }
                continue;
            }
            let next = match child {
                0 => {
                    self.nodes.push([0, 0]);
                    let n = self.nodes.len();
                    self.nodes[node][side] = n as i32;
                    n - 1
                }
                c if c > 0 => c as usize - 1,
                _ => continue,
            };
            if self.place(sym, next, len - 1) {
                return true;
            }
        }
        false
    }

    pub fn decode(&self, r: &mut BitReader) -> Result<u32> {
        let mut node = 0;
        loop {
            match self.nodes[node][r.bits(1)? as usize] {
                0 => return bad("unknown code"),
                c if c < 0 => return Ok((-1 - c) as u32),
                c => node = c as usize - 1,
            }
        }
    }
}

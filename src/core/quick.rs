use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

// For small keys made of numbers. The standard hasher guards against attackers, which took most of the time to load
#[derive(Clone, Copy, Default)]
pub struct Quick(u64);

pub type QuickMap<K, V> = HashMap<K, V, BuildHasherDefault<Quick>>;

impl Hasher for Quick {
    fn write(&mut self, bytes: &[u8]) {
        for chunk in bytes.chunks(4) {
            let mut word = [0; 4];
            word[..chunk.len()].copy_from_slice(chunk);
            self.write_u32(u32::from_le_bytes(word));
        }
    }

    fn write_u8(&mut self, n: u8) {
        self.write_u64(n as u64);
    }

    fn write_u32(&mut self, n: u32) {
        self.write_u64(n as u64);
    }

    fn write_u64(&mut self, n: u64) {
        self.0 = (self.0.rotate_left(5) ^ n).wrapping_mul(0x517c_c1b7_2722_0a95);
    }

    fn write_usize(&mut self, n: usize) {
        self.write_u64(n as u64);
    }

    // The high bits are the well mixed ones, and a map in wasm looks at the low 32
    fn finish(&self) -> u64 {
        self.0 ^ self.0 >> 32
    }
}

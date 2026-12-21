use std::collections::HashSet;
use std::hash::{BuildHasherDefault, Hasher};

#[cfg(target_pointer_width = "64")]
const FX_HASH_MULTIPLIER: usize = 0x517c_c1b7_2722_0a95;
#[cfg(target_pointer_width = "32")]
const FX_HASH_MULTIPLIER: usize = 0x9e37_79b9;

#[derive(Default)]
struct FxHasher(usize);

impl FxHasher {
    fn add_to_hash(&mut self, value: usize) {
        self.0 = (self.0.rotate_left(5) ^ value).wrapping_mul(FX_HASH_MULTIPLIER);
    }
}

impl Hasher for FxHasher {
    fn finish(&self) -> u64 {
        self.0 as u64
    }

    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.add_to_hash(byte as usize);
        }
    }

    fn write_usize(&mut self, value: usize) {
        self.add_to_hash(value);
    }

    fn write_i32(&mut self, value: i32) {
        self.add_to_hash(value as u32 as usize);
    }
}

type FailedStates = HashSet<(usize, usize, i32), BuildHasherDefault<FxHasher>>;

impl Solution {
    pub fn possibly_equals(s1: String, s2: String) -> bool {
        let mut failed = FailedStates::default();
        Self::recursive(s1.as_bytes(), s2.as_bytes(), 0, 0, 0, &mut failed)
    }

    fn recursive(
        s1: &[u8],
        s2: &[u8],
        i: usize,
        j: usize,
        delta: i32,
        failed: &mut FailedStates,
    ) -> bool {
        if i == s1.len() && j == s2.len() {
            return delta == 0;
        }
        let state = (i, j, delta);
        if failed.contains(&state) {
            return false;
        }

        if delta <= 0 {
            let mut num = 0;
            let mut k = i;
            while k < s1.len() && s1[k].is_ascii_digit() {
                num = num * 10 + i32::from(s1[k] - b'0');
                k += 1;
                if Self::recursive(s1, s2, k, j, delta + num, failed) {
                    return true;
                }
            }
        }
        if delta >= 0 {
            let mut num = 0;
            let mut k = j;
            while k < s2.len() && s2[k].is_ascii_digit() {
                num = num * 10 + i32::from(s2[k] - b'0');
                k += 1;
                if Self::recursive(s1, s2, i, k, delta - num, failed) {
                    return true;
                }
            }
        }

        let matched = match (s1.get(i), s2.get(j)) {
            (Some(a), _) if delta < 0 && a.is_ascii_lowercase() => {
                Self::recursive(s1, s2, i + 1, j, delta + 1, failed)
            }
            (_, Some(b)) if delta > 0 && b.is_ascii_lowercase() => {
                Self::recursive(s1, s2, i, j + 1, delta - 1, failed)
            }
            (Some(a), Some(b)) if delta == 0 && a == b && a.is_ascii_lowercase() => {
                Self::recursive(s1, s2, i + 1, j + 1, 0, failed)
            }
            _ => false,
        };
        if !matched {
            failed.insert(state);
        }
        matched
    }
}

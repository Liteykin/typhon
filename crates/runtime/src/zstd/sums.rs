//! The checksum of a frame, which is XXH64.

const P1: u64 = 0x9E3779B185EBCA87;
const P2: u64 = 0xC2B2AE3D27D4EB4F;
const P3: u64 = 0x165667B19E3779F9;
const P4: u64 = 0x85EBCA77C2B2AE63;
const P5: u64 = 0x27D4EB2F165667C5;

/// Data that isn't complete yet.
#[repr(C)]
pub struct Sum {
    lanes: [u64; 4],
    size: u64,
    rest: [u8; 32],
}

fn round(lane: u64, value: u64) -> u64 {
    lane.wrapping_add(value.wrapping_mul(P2)).rotate_left(31).wrapping_mul(P1)
}

impl Sum {
    pub fn start(&mut self) {
        self.lanes = [P1.wrapping_add(P2), P2, 0, 0u64.wrapping_sub(P1)];
        self.size = 0;
    }

    pub fn add(&mut self, mut data: &[u8]) {
        let known = self.size as usize % 32;
        self.size += data.len() as u64;
        if known > 0 {
            let (first, rest) = data.split_at(data.len().min(32 - known));
            self.rest[known..known + first.len()].copy_from_slice(first);
            if known + first.len() < 32 {
                return;
            }
            data = rest;
            self.lanes = stripe(self.lanes, &self.rest);
        }
        let (stripes, rest) = data.as_chunks();
        self.lanes = stripes.iter().fold(self.lanes, stripe);
        self.rest[..rest.len()].copy_from_slice(rest);
    }

    pub fn value(&self) -> u64 {
        let [one, two, three, four] = self.lanes;
        let mut all = if self.size < 32 {
            P5
        } else {
            let all = one.rotate_left(1).wrapping_add(two.rotate_left(7));
            let all = all.wrapping_add(three.rotate_left(12)).wrapping_add(four.rotate_left(18));
            self.lanes.iter().fold(all, |all, &lane| (all ^ round(0, lane)).wrapping_mul(P1).wrapping_add(P4))
        };
        all = all.wrapping_add(self.size);
        let (words, mut rest) = self.rest[..self.size as usize % 32].as_chunks();
        for word in words {
            all = (all ^ round(0, u64::from_le_bytes(*word))).rotate_left(27).wrapping_mul(P1).wrapping_add(P4);
        }
        if let Some((half, last)) = rest.split_first_chunk() {
            let half = u64::from(u32::from_le_bytes(*half));
            all = (all ^ half.wrapping_mul(P1)).rotate_left(23).wrapping_mul(P2).wrapping_add(P3);
            rest = last;
        }
        for &byte in rest {
            all = (all ^ u64::from(byte).wrapping_mul(P5)).rotate_left(11).wrapping_mul(P1);
        }
        all = (all ^ all >> 33).wrapping_mul(P2);
        all = (all ^ all >> 29).wrapping_mul(P3);
        all ^ all >> 32
    }
}

fn stripe(lanes: [u64; 4], data: &[u8; 32]) -> [u64; 4] {
    let (words, _) = data.as_chunks();
    core::array::from_fn(|at| round(lanes[at], u64::from_le_bytes(words[at])))
}

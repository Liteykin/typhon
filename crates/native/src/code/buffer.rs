//! The bytes of a function while they are written.

use super::Constant;

/// A place in the code that others can jump to, also before anybody knows where it is.
pub type Label = u32;

const UNKNOWN: u32 = u32::MAX;

/// How far away things are. A larger function needs longer instructions for that, and starts
/// again when it finds out.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Debug)]
pub enum Reach {
    Near,
    Middle,
    Far,
}

pub struct Buffer {
    pub bytes: Vec<u8>,
    #[cfg_attr(not(any(test, target_arch = "aarch64")), expect(dead_code, reason = "only ARM64 asks"))]
    pub reach: Reach,
    labels: Vec<u32>,
    /// Where something is missing, the label it is about, and what the processor calls this
    /// kind of place.
    jumps: Vec<(u32, Label, u8)>,
    /// The same for what comes after the code.
    pub data: Vec<(u32, Constant, u8)>,
}

impl Buffer {
    pub fn new(reach: Reach, size: usize) -> Buffer {
        Buffer { bytes: Vec::with_capacity(size), reach, labels: vec![], jumps: vec![], data: vec![] }
    }

    pub fn here(&self) -> u32 {
        self.bytes.len() as u32
    }

    pub fn word(&mut self, word: u32) {
        self.bytes.extend(word.to_le_bytes());
    }

    pub fn new_label(&mut self) -> Label {
        self.labels.push(UNKNOWN);
        self.labels.len() as Label - 1
    }

    /// Says that a label is here.
    pub fn place(&mut self, label: Label) {
        self.labels[label as usize] = self.here();
    }

    /// Where a label is, if that is known.
    pub fn find(&self, label: Label) -> Option<u32> {
        Some(self.labels[label as usize]).filter(|&place| place != UNKNOWN)
    }

    /// The way to a label has to be filled in here.
    pub fn refer(&mut self, label: Label, kind: u8) {
        self.jumps.push((self.here(), label, kind));
    }

    /// The way to something after the code has to be filled in here.
    pub fn refer_data(&mut self, constant: Constant, kind: u8) {
        self.data.push((self.here(), constant, kind));
    }

    /// Fills in the ways to all labels. Says if none of them is too far away.
    pub fn finish(&mut self, fill_in: impl Fn(&mut [u8], usize, u8, i64) -> bool) -> bool {
        std::mem::take(&mut self.jumps).into_iter().all(|(at, label, kind)| {
            let to = self.find(label).expect("every label has a place");
            fill_in(&mut self.bytes, at as usize, kind, to as i64 - at as i64)
        })
    }
}

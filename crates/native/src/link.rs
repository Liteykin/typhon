//! Places functions next to each other, and fills in the distances between them.

use crate::Program;
use crate::code::Written;
use crate::image::{Entry, Tables};
use typhon_ir::Outlook;
use typhon_runtime::Code;

const ALIGNMENT: usize = 32;

/// The machine code of one function, before it has an address.
pub struct Piece {
    /// The number of the function, plus [`WIDE`](typhon_ir::WIDE) for its wide version.
    pub function: u32,
    /// Two functions with the same fingerprint have the same code.
    pub fingerprint: u128,
    pub written: Written,
}

/// Puts the pieces, sorted by function, into one image.
pub fn link(pieces: Vec<Piece>, program: &typhon_lower::Program, outlook: &Outlook, wide: bool) -> Program {
    let mut size = 0;
    let mut tables = Tables::default();
    for Piece { function, fingerprint, written } in &pieces {
        tables.entries.push(Entry {
            fingerprint: *fingerprint,
            function: *function,
            start: size as u32,
            size: written.code.len() as u32,
            calls: tables.calls.len() as u32,
            traps: tables.traps.len() as u32,
            handlers: tables.handlers.len() as u32,
            origins: tables.origins.len() as u32,
        });
        size += written.code.len().next_multiple_of(ALIGNMENT);
        tables.calls.extend(&written.calls);
        tables.traps.extend(&written.traps);
        tables.handlers.extend(&written.handlers);
        tables.origins.extend(&written.origins);
    }
    tables.module = program.module();
    tables.globals = program.globals.len() as u32;
    tables.layouts = program.packed_layouts();
    tables.hooks = (program.hooks.iter())
        .flat_map(|hooked| {
            let looks = outlook.looks[hooked.function as usize] as u32;
            hooked.shapes.iter().map(move |&shape| [shape.into(), hooked.hook as u32, hooked.function, looks])
        })
        .collect();
    tables.wide = wide as u32;
    let code = Code::new(size, |memory| {
        for (Piece { written, .. }, entry) in pieces.iter().zip(&tables.entries) {
            let start = entry.start as usize;
            memory[start..start + written.code.len()].copy_from_slice(&written.code);
            for &[at, callee] in &written.calls {
                let callee = tables.find(written.callees[callee as usize]);
                let to = callee.expect("everything that is called was compiled").start as usize;
                let at = start + at as usize;
                fill_in(memory[at..].first_chunk_mut().expect("calls are inside of the code"), at, to);
            }
        }
    });
    Program::new(code, tables)
}

/// Writes where the function that is called starts, seen from the call. An earlier distance is
/// overwritten.
fn fill_in(place: &mut [u8; 4], at: usize, to: usize) {
    let distance = to as i64 - at as i64;
    let word = if cfg!(target_arch = "aarch64") {
        // `bl` counts in instructions, with 26 bits.
        assert!((-(1 << 27)..1 << 27).contains(&distance), "the program is too large");
        u32::from_le_bytes(*place) & 0xFC00_0000 | (distance >> 2) as u32 & 0x03FF_FFFF
    } else {
        // x86-64 counts from the end of the instruction, which is 4 bytes further.
        i32::try_from(distance - 4).expect("the program is too large") as u32
    };
    *place = word.to_le_bytes();
}

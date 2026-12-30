//! Places functions next to each other, and fills in the distances between them.

use crate::Program;
use crate::image::{Entry, Tables};
use cranelift_codegen::binemit::Reloc;
use cranelift_codegen::ir::{self, ExternalName};
use cranelift_codegen::{MachReloc, RelocTarget};
use typhon_ir::{Outlook, layout};
use typhon_runtime::Code;

const ALIGNMENT: usize = 32;

/// The spaces of names: functions, texts as objects, and texts as plain characters.
pub const FUNCTIONS: u32 = 0;
pub const TEXTS: u32 = 1;
pub const BYTES: u32 = 2;
/// Objects without any parts, by their shape.
pub const WHOLE: u32 = 3;
/// The items of lists that are written out in the code.
pub const TABLES: u32 = 4;

/// The machine code of one function, before it has an address.
pub struct Piece {
    /// The number of the function, plus [`WIDE`](typhon_ir::WIDE) for its wide version.
    pub function: u32,
    /// Two functions with the same fingerprint have the same code.
    pub fingerprint: u128,
    /// The code, followed by its texts.
    pub code: Vec<u8>,
    pub links: Vec<Link>,
    /// The functions that `links` refers to, by their index here.
    pub callees: Vec<u32>,
    /// The offsets of instructions that stop the program, each with its
    /// [`Failure`](typhon_ir::Failure).
    pub traps: Vec<[u32; 2]>,
    /// The offset where each call returns to, and the one where it returns to if the result needs
    /// more than 64 bits.
    pub handlers: Vec<[u32; 2]>,
    /// The start and the end of a stretch of code, and the operation that it comes from.
    pub origins: Vec<[u32; 3]>,
}

/// A place in the code that contains the distance to something else.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Link {
    pub at: u32,
    pub kind: Kind,
    /// For calls, an index in [`Piece::callees`]. Otherwise, the offset of the data from the start
    /// of the piece.
    pub to: u32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
#[repr(u32)]
pub enum Kind {
    Call,
    /// ARM finds data in two steps: the page, and the offset in the page.
    Page,
    PageOffset,
    /// x86-64 needs only one step.
    Data,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Call, Kind::Page, Kind::PageOffset, Kind::Data];
}

/// The links that Cranelift left open. `texts` has the offset of each text, `wholes` that of the
/// object of each shape, and `tables` that of the items of each list.
pub fn links(
    relocs: &[MachReloc],
    func: &ir::Function,
    texts: &[u32],
    wholes: &[(u16, u32)],
    tables: &[u32],
) -> Vec<Link> {
    let link = |reloc: &MachReloc| {
        let RelocTarget::ExternalName(ExternalName::User(name)) = reloc.target else {
            unreachable!("only our own functions and texts have names");
        };
        let name = &func.params.user_named_funcs()[name];
        assert!(matches!(reloc.addend, 0 | -4), "this distance never comes up: {reloc:?}");
        let text = || match name.namespace {
            TEXTS => texts[name.index as usize] - layout::BYTES,
            TABLES => tables[name.index as usize],
            WHOLE => wholes.iter().find(|w| u32::from(w.0) == name.index).expect("it was placed").1,
            _ => texts[name.index as usize],
        };
        let (kind, to) = match reloc.kind {
            Reloc::Arm64Call | Reloc::X86CallPCRel4 if name.namespace == FUNCTIONS => (Kind::Call, name.index),
            Reloc::Aarch64AdrPrelPgHi21 => (Kind::Page, text()),
            Reloc::Aarch64AddAbsLo12Nc => (Kind::PageOffset, text()),
            Reloc::X86CallPCRel4 | Reloc::X86PCRel4 => (Kind::Data, text()),
            _ => unreachable!("this kind of link never comes up: {reloc:?}"),
        };
        Link { at: reloc.offset, kind, to }
    };
    relocs.iter().map(link).collect()
}

/// Puts the pieces, sorted by function, into one image.
pub fn link(pieces: Vec<Piece>, program: &typhon_lower::Program, outlook: &Outlook, wide: bool) -> Program {
    let mut size = 0;
    let mut tables = Tables::default();
    for piece in &pieces {
        tables.entries.push(Entry {
            fingerprint: piece.fingerprint,
            function: piece.function,
            start: size as u32,
            size: piece.code.len() as u32,
            links: tables.links.len() as u32,
            traps: tables.traps.len() as u32,
            handlers: tables.handlers.len() as u32,
            origins: tables.origins.len() as u32,
        });
        size += piece.code.len().next_multiple_of(ALIGNMENT);
        tables.links.extend(&piece.links);
        tables.traps.extend(&piece.traps);
        tables.handlers.extend(&piece.handlers);
        tables.origins.extend(&piece.origins);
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
        for (piece, entry) in pieces.iter().zip(&tables.entries) {
            let start = entry.start as usize;
            memory[start..start + piece.code.len()].copy_from_slice(&piece.code);
            for link in &piece.links {
                let to = match link.kind {
                    Kind::Call => {
                        let callee = tables.find(piece.callees[link.to as usize]);
                        callee.expect("everything that is called was compiled").start as usize
                    }
                    _ => start + link.to as usize,
                };
                let at = start + link.at as usize;
                fill_in(memory[at..].first_chunk_mut().expect("links are inside of the code"), link.kind, at, to);
            }
        }
    });
    Program::new(code, tables)
}

/// Writes where `to` is, seen from `at`. Both count from the start of the image, which is always
/// the start of a page. An earlier distance is overwritten.
fn fill_in(place: &mut [u8; 4], kind: Kind, at: usize, to: usize) {
    let word = u32::from_le_bytes(*place);
    let distance = to as i64 - at as i64;
    let word = match kind {
        Kind::Call if cfg!(target_arch = "aarch64") => {
            // `bl` counts in instructions, with 26 bits.
            assert!((-(1 << 27)..1 << 27).contains(&distance), "the program is too large");
            word & 0xFC00_0000 | (distance >> 2) as u32 & 0x03FF_FFFF
        }
        // x86-64 counts from the end of the instruction, which is 4 bytes further.
        Kind::Call | Kind::Data => i32::try_from(distance - 4).expect("the program is too large") as u32,
        Kind::Page => {
            // `adrp` counts in pages of 4096 bytes. Its two lowest bits come first.
            let pages = (to as i64 >> 12) - (at as i64 >> 12);
            word & 0x9F00_001F | (pages as u32 & 3) << 29 | (pages as u32 >> 2 & 0x7_FFFF) << 5
        }
        Kind::PageOffset => word & !(0xFFF << 10) | (to as u32 & 0xFFF) << 10,
    };
    *place = word.to_le_bytes();
}

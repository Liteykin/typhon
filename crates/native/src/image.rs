//! A compiled program: one block of code and a few tables about it. It can be written to a file and
//! read back.

use crate::link::{Kind, Link, Piece};
use std::collections::HashMap;
use std::sync::OnceLock;
use typhon_base::Hasher;
use typhon_ir::Val;
use typhon_runtime::Code;

/// A program in memory, ready to run.
pub struct Program {
    pub(crate) code: Code,
    pub(crate) tables: Tables,
    /// The same program with all wide versions, once a number was too large for this one.
    pub(crate) wider: OnceLock<Box<Program>>,
}

#[derive(Default)]
pub(crate) struct Tables {
    /// The number of the function for the module's own code, where the program starts.
    pub module: u32,
    /// The number of module variables.
    pub globals: u32,
    /// The layouts of its objects, see [`typhon_ir::Layout::pack`].
    pub layouts: Vec<u8>,
    /// The questions that the runtime can ask about objects: their shape, the question, the
    /// function, and 1 if the function works with ints in objects that can be large.
    pub hooks: Vec<[u32; 4]>,
    /// 1 if the program has the wide versions too.
    pub wide: u32,
    /// All functions, sorted by their number and by their place in the code.
    pub entries: Vec<Entry>,
    // The parts for each function follow each other. [`Piece`] describes them.
    pub links: Vec<Link>,
    pub traps: Vec<[u32; 2]>,
    pub handlers: Vec<[u32; 2]>,
    pub origins: Vec<[u32; 3]>,
}

pub(crate) struct Entry {
    pub fingerprint: u128,
    pub function: u32,
    pub start: u32,
    pub size: u32,
    // The index of its first part in each table. The parts end where those of the next entry start.
    pub links: u32,
    pub traps: u32,
    pub handlers: u32,
    pub origins: u32,
}

/// The part of a table that belongs to one entry.
fn part<'t, T>(table: &'t [T], entries: &[Entry], index: usize, start: impl Fn(&Entry) -> u32) -> &'t [T] {
    let end = entries.get(index + 1).map_or(table.len(), |next| start(next) as usize);
    &table[start(&entries[index]) as usize..end]
}

impl Tables {
    pub fn find(&self, function: u32) -> Option<&Entry> {
        let index = self.entries.binary_search_by_key(&function, |entry| entry.function).ok()?;
        Some(&self.entries[index])
    }

    pub fn traps(&self, index: usize) -> &[[u32; 2]] {
        part(&self.traps, &self.entries, index, |e| e.traps)
    }

    pub fn handlers(&self, index: usize) -> &[[u32; 2]] {
        part(&self.handlers, &self.entries, index, |e| e.handlers)
    }

    pub fn origins(&self, index: usize) -> &[[u32; 3]] {
        part(&self.origins, &self.entries, index, |e| e.origins)
    }
}

impl Program {
    pub(crate) fn new(code: Code, tables: Tables) -> Program {
        Program { code, tables, wider: OnceLock::new() }
    }

    /// The same program with the wide versions of its functions, if it needed them.
    pub fn wider(&self) -> Option<&Program> {
        self.wider.get().map(|program| &**program)
    }

    /// The size of the machine code in bytes.
    pub fn size(&self) -> usize {
        self.tables.entries.iter().map(|entry| entry.size as usize).sum()
    }

    /// The size of a function's code in bytes, if it has any of its own.
    pub fn size_of(&self, function: u32) -> Option<u32> {
        self.tables.find(function).map(|entry| entry.size)
    }

    /// The operations of each function, with the size of their code in bytes.
    pub fn costs(&self) -> impl Iterator<Item = (u32, Val, u32)> {
        let entries = self.tables.entries.iter().enumerate();
        entries.flat_map(|(index, entry)| {
            self.tables.origins(index).iter().map(|&[start, end, op]| (entry.function, Val(op), end - start))
        })
    }

    /// The index of the function with each fingerprint.
    pub(crate) fn known(&self) -> HashMap<u128, usize> {
        self.tables.entries.iter().enumerate().map(|(index, entry)| (entry.fingerprint, index)).collect()
    }

    /// Takes a function out again, to use it as `function` in another program.
    pub(crate) fn piece(&self, index: usize, function: u32, callees: Vec<u32>) -> Piece {
        let entry = &self.tables.entries[index];
        let start = entry.start as usize;
        Piece {
            function,
            fingerprint: entry.fingerprint,
            code: self.code.bytes()[start..start + entry.size as usize].to_vec(),
            links: part(&self.tables.links, &self.tables.entries, index, |e| e.links).to_vec(),
            callees,
            traps: self.tables.traps(index).to_vec(),
            handlers: self.tables.handlers(index).to_vec(),
            origins: self.tables.origins(index).to_vec(),
        }
    }

    /// The program as bytes: a fingerprint of the rest, sizes, tables, and the code.
    pub fn save(&self) -> Vec<u8> {
        let tables = &self.tables;
        let code = self.code.bytes();
        let mut words = vec![0; 4];
        words.extend([
            code.len() as u32,
            tables.module,
            tables.globals,
            tables.wide,
            tables.entries.len() as u32,
            tables.links.len() as u32,
            tables.traps.len() as u32,
            tables.handlers.len() as u32,
            tables.origins.len() as u32,
            tables.layouts.len() as u32,
            tables.hooks.len() as u32,
        ]);
        for entry in &tables.entries {
            words.extend((0..4).map(|i| (entry.fingerprint >> (32 * i)) as u32));
            words.extend([entry.function, entry.start, entry.size]);
            words.extend([entry.links, entry.traps, entry.handlers, entry.origins]);
        }
        words.extend(tables.links.iter().flat_map(|link| [link.at, link.kind as u32, link.to]));
        words.extend(tables.traps.iter().flatten());
        words.extend(tables.handlers.iter().flatten());
        words.extend(tables.origins.iter().flatten());
        words.extend(tables.hooks.iter().flatten());
        let mut bytes: Vec<u8> = words.iter().flat_map(|word| word.to_le_bytes()).collect();
        bytes.extend(code);
        bytes.extend(&tables.layouts);
        let mut hasher = Hasher::default();
        hasher.add_bytes(&bytes[16..]);
        bytes[..16].copy_from_slice(&hasher.finish().to_le_bytes());
        bytes
    }

    /// Reads what [`Program::save`] wrote. Returns `None` if the bytes were changed.
    pub fn load(bytes: &[u8]) -> Option<Program> {
        let (fingerprint, rest) = bytes.split_first_chunk()?;
        let mut hasher = Hasher::default();
        hasher.add_bytes(rest);
        if hasher.finish() != u128::from_le_bytes(*fingerprint) {
            return None;
        }
        let mut words = Words(rest);
        let [size, module, globals, wide, entries, links, traps, handlers, origins, layouts_size, hooks] =
            words.take()?;
        let entries = words.list(entries, |[a, b, c, d, function, start, size, links, traps, handlers, origins]| {
            let fingerprint = [a, b, c, d].iter().rev().fold(0, |all, &part| all << 32 | part as u128);
            Some(Entry { fingerprint, function, start, size, links, traps, handlers, origins })
        })?;
        let links = words.list(links, |[at, kind, to]| Some(Link { at, kind: *Kind::ALL.get(kind as usize)?, to }))?;
        let traps = words.list(traps, Some)?;
        let handlers = words.list(handlers, Some)?;
        let origins = words.list(origins, Some)?;
        let hooks = words.list(hooks, Some)?;
        let (code, layouts) = words.0.split_at_checked(size as usize)?;
        if layouts.len() != layouts_size as usize {
            return None;
        }
        let layouts = layouts.to_vec();
        let code = Code::new(code.len(), |memory| memory.copy_from_slice(code));
        let tables = Tables { module, globals, layouts, hooks, wide, entries, links, traps, handlers, origins };
        Some(Program::new(code, tables))
    }
}

/// The part of a saved program that wasn't read yet.
struct Words<'b>(&'b [u8]);

impl Words<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u32; N]> {
        let (words, rest) = self.0.split_at_checked(4 * N)?;
        self.0 = rest;
        let (words, _) = words.as_chunks();
        Some(std::array::from_fn(|i| u32::from_le_bytes(words[i])))
    }

    fn list<const N: usize, T>(&mut self, count: u32, read: impl Fn([u32; N]) -> Option<T>) -> Option<Vec<T>> {
        (0..count).map(|_| read(self.take()?)).collect()
    }
}

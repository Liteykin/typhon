//! Packs data with LZ77 and Huffman codes into bits, and unpacks it again.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

enum Token {
    Byte(u8),
    /// A part that was there before.
    Repeat {
        length: usize,
        distance: usize,
    },
}

const SHORTEST: usize = 3;
const LONGEST: usize = 66;
const WINDOW_BITS: usize = 15;
const CANDIDATES: usize = 12;
const END: usize = 256 + LONGEST - SHORTEST + 1;

#[derive(Default)]
struct BitWriter {
    data: Vec<u8>,
    waiting: usize,
    count: usize,
}

impl BitWriter {
    fn write(&mut self, value: usize, width: usize) {
        self.waiting = self.waiting << width | value;
        self.count += width;
        while self.count >= 8 {
            self.count -= 8;
            self.data.push((self.waiting >> self.count) as u8);
            self.waiting &= (1 << self.count) - 1;
        }
    }

    fn finish(mut self) -> Vec<u8> {
        if self.count > 0 {
            self.write(0, 8 - self.count);
        }
        self.data
    }
}

struct BitReader<'a> {
    data: &'a [u8],
    at: usize,
}

impl BitReader<'_> {
    fn bit(&mut self) -> usize {
        let bit = self.data[self.at >> 3] >> (7 - (self.at & 7)) & 1;
        self.at += 1;
        bit as usize
    }

    fn read(&mut self, width: usize) -> usize {
        (0..width).fold(0, |value, _| value << 1 | self.bit())
    }
}

fn common_length(data: &[u8], first: usize, second: usize) -> usize {
    data[second..].iter().take(LONGEST).zip(&data[first..]).take_while(|(a, b)| a == b).count()
}

fn find_repeats(data: &[u8]) -> Vec<Token> {
    let mut tokens = vec![];
    let mut seen: HashMap<&[u8], Vec<usize>> = HashMap::new();
    let start = |at: usize| &data[at..data.len().min(at + SHORTEST)];
    let mut at = 0;
    while at < data.len() {
        let (mut length, mut distance) = (1, 0);
        for &place in seen.get(start(at)).into_iter().flatten().rev().take(CANDIDATES) {
            if at - place >= 1 << WINDOW_BITS {
                break;
            }
            let common = common_length(data, place, at);
            if common > length {
                (length, distance) = (common, at - place);
            }
        }
        if length < SHORTEST {
            tokens.push(Token::Byte(data[at]));
            length = 1;
        } else {
            tokens.push(Token::Repeat { length, distance });
        }
        for place in at..at + length {
            seen.entry(start(place)).or_default().push(place);
        }
        at += length;
    }
    tokens
}

/// How many bits each symbol gets, by joining the two lightest trees until one is left.
fn code_lengths(weights: &[usize]) -> Vec<usize> {
    let used = weights.iter().enumerate().filter(|&(_, &weight)| weight > 0);
    let mut heap: BinaryHeap<Reverse<(usize, usize)>> =
        used.map(|(symbol, &weight)| Reverse((weight, symbol))).collect();
    let mut joined = vec![];
    while let Some(Reverse((weight, left))) = heap.pop()
        && let Some(Reverse((other, right))) = heap.pop()
    {
        heap.push(Reverse((weight + other, END + 1 + joined.len())));
        joined.push([left, right]);
    }
    let mut depths = vec![0; END + 1 + joined.len()];
    for (i, branches) in joined.iter().enumerate().rev() {
        for &branch in branches {
            depths[branch] = depths[END + 1 + i] + 1;
        }
    }
    depths.truncate(END + 1);
    depths
}

/// Counts up through the symbols from the shortest to the longest, so that the lengths are all one needs.
fn codes(lengths: &[usize]) -> Vec<usize> {
    let mut result = vec![0; lengths.len()];
    let mut order: Vec<(usize, usize)> = lengths.iter().copied().zip(0..).filter(|&(length, _)| length > 0).collect();
    order.sort();
    let (mut code, mut previous) = (0, 0);
    for (length, symbol) in order {
        code <<= length - previous;
        result[symbol] = code;
        code += 1;
        previous = length;
    }
    result
}

fn pack(data: &[u8]) -> Vec<u8> {
    let tokens = find_repeats(data);
    let symbol = |token: &Token| match token {
        Token::Byte(byte) => *byte as usize,
        Token::Repeat { length, .. } => 256 + length - SHORTEST,
    };
    let mut weights = vec![0; END + 1];
    weights[0] = 1;
    weights[END] = 1;
    for token in &tokens {
        weights[symbol(token)] += 1;
    }
    let lengths = code_lengths(&weights);
    let table = codes(&lengths);
    let mut writer = BitWriter::default();
    for &length in &lengths {
        writer.write(length, 5);
    }
    for token in &tokens {
        writer.write(table[symbol(token)], lengths[symbol(token)]);
        if let Token::Repeat { distance, .. } = token {
            writer.write(*distance, WINDOW_BITS);
        }
    }
    writer.write(table[END], lengths[END]);
    writer.finish()
}

#[derive(Clone, Copy)]
enum Branch {
    Nothing,
    Node(usize),
    Symbol(usize),
}

fn unpack(packed: &[u8]) -> Vec<u8> {
    let mut reader = BitReader { data: packed, at: 0 };
    let lengths: Vec<usize> = (0..=END).map(|_| reader.read(5)).collect();
    let mut nodes = vec![[Branch::Nothing; 2]];
    for (symbol, (code, &length)) in codes(&lengths).into_iter().zip(&lengths).enumerate() {
        let mut node = 0;
        for i in (1..length).rev() {
            let bit = code >> i & 1;
            node = match nodes[node][bit] {
                Branch::Node(next) => next,
                _ => {
                    nodes[node][bit] = Branch::Node(nodes.len());
                    nodes.push([Branch::Nothing; 2]);
                    nodes.len() - 1
                }
            };
        }
        if length > 0 {
            nodes[node][code & 1] = Branch::Symbol(symbol);
        }
    }
    let mut data = vec![];
    let mut node = 0;
    loop {
        let symbol = match nodes[node][reader.bit()] {
            Branch::Symbol(symbol) => symbol,
            Branch::Node(next) => {
                node = next;
                continue;
            }
            Branch::Nothing => panic!("a code that no symbol has"),
        };
        node = 0;
        if symbol == END {
            return data;
        }
        if symbol < 256 {
            data.push(symbol as u8);
            continue;
        }
        let distance = reader.read(WINDOW_BITS);
        for _ in 0..symbol - 256 + SHORTEST {
            data.push(data[data.len() - distance]);
        }
    }
}

struct Random(i64);

impl Random {
    fn below(&mut self, limit: i64) -> i64 {
        self.0 = (self.0 * 1_103_515_245 + 12_345) % (1 << 31);
        (self.0 >> 8) % limit
    }
}

/// Words that are made of syllables, where the first ones come up more often.
fn story(random: &mut Random, count: i64) -> Vec<u8> {
    let syllables = ["ka", "to", "mi", "ren", "sol", "va", "du", "pe", "lin", "gor", "ash", "el"];
    let mut word = || {
        let count = random.below(3) + 1;
        (0..count).map(|_| syllables[random.below(12) as usize]).collect::<String>()
    };
    let words: Vec<String> = (0..800).map(|_| word()).collect();
    let mut pick = || {
        let limit = random.below(800) + 1;
        words[random.below(limit) as usize].as_str()
    };
    let text: Vec<&str> = (0..count).map(|_| pick()).collect();
    text.join(" ").into_bytes()
}

fn main() {
    let mut random = Random(77);
    let story = story(&mut random, 150_000);
    let table: Vec<String> = (0..50_000_i64).map(|i| format!("{i},{},{}", i * i % 1000, random.below(100))).collect();
    let noise = (0..100_000).map(|_| random.below(256) as u8).collect();
    let samples = [
        ("story", story),
        ("table", table.join("\n").into_bytes()),
        ("noise", noise),
        ("empty", vec![]),
        ("zeros", vec![0; 200_000]),
    ];
    for (name, data) in samples {
        let packed = pack(&data);
        let checksum = packed.iter().fold(0, |checksum, &byte| (checksum * 31 + byte as i64) % 1_000_000_007);
        let result = if unpack(&packed) == data { "same" } else { "different" };
        println!("{name}: {} -> {} bytes, checksum {checksum}, {result} after unpacking", data.len(), packed.len());
    }
}

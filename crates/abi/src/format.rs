//! How a format such as `{x:>+10,.2f}` is passed from compiled code to the runtime.

/// Everything about a format except the width and the precision, which can change with each use.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Format {
    pub fill: char,
    /// One of `<`, `>`, `^` and `=`, or 0 if it depends on the type.
    pub align: u8,
    /// What a positive number gets: `+`, a space, or `-` for nothing.
    pub sign: u8,
    /// Whether the format has a `#`.
    pub alternate: bool,
    /// The separator between groups of digits: `,` or `_`, or 0 for none.
    pub group: u8,
    /// The letter at the end, or 0.
    pub kind: u8,
}

impl Format {
    pub const PLAIN: Format = Format { fill: ' ', align: 0, sign: b'-', alternate: false, group: 0, kind: 0 };

    pub fn pack(self) -> i64 {
        let rest = [self.align, self.sign, self.group | (self.alternate as u8) << 7, self.kind];
        (self.fill as i64) << 32 | u32::from_le_bytes(rest) as i64
    }

    pub fn unpack(packed: i64) -> Format {
        let [align, sign, group, kind] = (packed as u32).to_le_bytes();
        let fill = char::from_u32((packed >> 32) as u32).unwrap_or(' ');
        Format { fill, align, sign, alternate: group >> 7 == 1, group: group & 127, kind }
    }
}

/// How `PrintQuoted` writes a text: as in code, the same in ASCII, or in ASCII without quotes for a
/// text that already looks like code.
pub const QUOTED: i64 = 0;
pub const QUOTED_ASCII: i64 = 1;
pub const ESCAPED: i64 = 2;

/// What `TextCase` does with the letters of a text.
pub const TITLE: i64 = 0;
pub const CAPITALIZE: i64 = 1;
pub const SWAP: i64 = 2;
/// For comparisons that ignore the case.
pub const FOLD: i64 = 3;

/// The tests that `TextIs` knows, by the name of the method.
pub const TESTS: [&str; 12] = [
    "isalnum",
    "isalpha",
    "isascii",
    "isdecimal",
    "isdigit",
    "isidentifier",
    "islower",
    "isnumeric",
    "isprintable",
    "isspace",
    "istitle",
    "isupper",
];

#[test]
fn formats_survive_packing() {
    let format = Format { fill: '😀', align: b'^', sign: b'+', alternate: true, group: b'_', kind: b'x' };
    assert_eq!(Format::unpack(format.pack()), format);
    assert_eq!(Format::unpack(Format::PLAIN.pack()), Format::PLAIN);
}

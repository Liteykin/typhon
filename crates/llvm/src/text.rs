//! Short code for common operations on texts.

use crate::function::Translator;
use crate::growing::Known;
use typhon_ir::{Op, Part, Range, Routine, Val, layout, place};
use typhon_runtime::{LAST_RUN, RUN};

/// A few bytes to add to a text.
struct Short {
    /// The number of bytes to add. More can be written behind them, up to 8 in total.
    size: usize,
    bits: u32,
    value: String,
    characters: usize,
}

impl Translator<'_, '_> {
    pub fn field(&mut self, text: &str, offset: u32) -> String {
        self.value(format_args!("getelementptr inbounds i8, ptr {text}, i64 {offset}"))
    }

    /// The code point of a character. Almost every text is ASCII, and then each character is a
    /// byte. In any other, most have ASCII characters next to them, and the runtime notes where.
    pub fn text_code(&mut self, v: Val, args: &[String]) {
        let (text, sizes) = (&args[0], self.constants.memory_note(place::SIZES));
        let length_note = self.constants.memory_note(Part::Length as u32);
        let letters = format!(", !tbaa !{}", self.constants.memory_note(place::LETTERS));
        let at = self.field(text, layout::SIZE);
        let size = self.value(format_args!("load i32, ptr {at}, !tbaa !{sizes}"));
        let size = self.value(format_args!("zext i32 {size} to i64"));
        let at = self.field(text, layout::PARTS[Part::Length as usize]);
        let length = self.value(format_args!("load i64, ptr {at}, !tbaa !{length_note}"));
        let is_ascii = self.value(format_args!("icmp eq i64 {size}, {length}"));
        let labels = ["ascii", "unicode", "known", "look", "after"].map(|label| self.new_label(label));
        let [fast, other, near, slow, after] = labels;
        self.line(format_args!("br i1 {is_ascii}, label %{fast}, label %{other}, !prof !1"));
        self.start(other);
        // Routines that are said to only read change this. So nothing here may move, and the numbers
        // belong together.
        let [known, first, count, shift] = RUN.map(|part| {
            let at = LAST_RUN + part;
            self.value(format_args!("load volatile i64, ptr getelementptr (i8, ptr @typhon_context, i64 {at})"))
        });
        let address = self.value(format_args!("ptrtoint ptr {text} to i64"));
        let is_same = self.value(format_args!("icmp eq i64 {known}, {address}"));
        let index = self.value(format_args!("sub i64 {}, {first}", args[1]));
        let is_near = self.value(format_args!("icmp ult i64 {index}, {count}"));
        let is_known = self.value(format_args!("and i1 {is_same}, {is_near}"));
        self.line(format_args!("br i1 {is_known}, label %{near}, label %{slow}, !prof !1"));
        self.start(slow.clone());
        let found = self.runtime(v, Routine::TextCode, args);
        self.line(format_args!("br label %{after}"));
        // The first load is volatile as well, or LLVM makes one of both, and then ASCII needs an
        // instruction more.
        let ways = [(near, shift, "volatile ", String::new()), (fast, layout::BYTES.to_string(), "", letters)];
        let mut values = format!("[ {found}, %{slow} ]");
        for (label, shift, how, note) in ways {
            self.start(label.clone());
            let start = self.value(format_args!("getelementptr inbounds i8, ptr {text}, i64 {shift}"));
            let at = self.value(format_args!("getelementptr inbounds i8, ptr {start}, i64 {}", args[1]));
            let byte = self.value(format_args!("load {how}i8, ptr {at}{note}"));
            let byte = self.value(format_args!("zext i8 {byte} to i64"));
            self.line(format_args!("br label %{after}"));
            values += &format!(", [ {byte}, %{label} ]");
        }
        self.start(after);
        self.line(format_args!("%v{} = phi i64 {values}", v.0));
    }

    /// ASCII letters live in one table. Only the selected address must be in bounds.
    pub fn text_letter(&mut self, v: Val, code: Val, args: &[String]) {
        let stride = layout::BYTES + 8;
        let letter = self.value(format_args!("getelementptr [{stride} x i8], ptr @typhon_letters, i64 {}", args[0]));
        if self.range(code).within(Range::new(0, 127)) {
            self.same(v, &letter);
        } else {
            let ascii = self.value(format_args!("icmp ult i64 {}, 128", args[0]));
            self.or_else(v, &ascii, &letter, |this| this.rare_runtime(v, Routine::Letter, args));
        }
    }

    /// The first eight bytes, padded with zeros, and the size decide a comparison with a short literal.
    pub fn compare_literal(&mut self, v: Val, which: Routine, list: &[Val], args: &[String]) -> bool {
        if self.program.is_measuring() {
            return false;
        }
        let Some((side, text)) = list.iter().enumerate().find_map(|(side, &arg)| {
            let Op::Text(index) = self.f.op(arg) else { return None };
            let text = &self.f.texts[index as usize];
            (text.len() <= 8).then_some((side, text))
        }) else {
            return false;
        };
        let other = &args[1 - side];
        let len = text.len();
        let mut bytes = [0; 8];
        bytes[..len].copy_from_slice(text.as_bytes());
        let before = self.label.clone();
        let after = self.new_label("after");
        if which == Routine::TextEqual {
            // Equality also accepts None.
            let some = self.new_label("some");
            let none = self.value(format_args!("icmp eq ptr {other}, null"));
            self.line(format_args!("br i1 {none}, label %{after}, label %{some}, !prof !0"));
            self.start(some);
        }
        let sizes = self.constants.memory_note(place::SIZES);
        let letters = self.constants.memory_note(place::LETTERS);
        let at = self.field(other, layout::SIZE);
        let size = self.value(format_args!("load i32, ptr {at}, !tbaa !{sizes}"));
        let at = self.field(other, layout::BYTES);
        let word = self.value(format_args!("load i64, ptr {at}, !tbaa !{letters}"));
        if which == Routine::TextEqual {
            let same_size = self.value(format_args!("icmp eq i32 {size}, {len}"));
            let same_word = self.value(format_args!("icmp eq i64 {word}, {}", u64::from_le_bytes(bytes)));
            let equal = self.value(format_args!("and i1 {same_size}, {same_word}"));
            let result = self.value(format_args!("zext i1 {equal} to i64"));
            let from = self.label.clone();
            self.line(format_args!("br label %{after}"));
            self.start(after);
            self.line(format_args!("%v{} = phi i64 [ 0, %{before} ], [ {result}, %{from} ]", v.0));
        } else {
            // In byte order, the first character carries the most weight. A tie goes to the longer text.
            let head = self.value(format_args!("call i64 @llvm.bswap.i64(i64 {word})"));
            let literal = u64::from_be_bytes(bytes);
            let same = self.value(format_args!("icmp eq i64 {head}, {literal}"));
            let less = self.value(format_args!("icmp ult i64 {head}, {literal}"));
            let shorter = self.value(format_args!("icmp ult i32 {size}, {len}"));
            let same_size = self.value(format_args!("icmp eq i32 {size}, {len}"));
            let (lt, gt) = if side == 0 { (1, -1) } else { (-1, 1) };
            let order = self.value(format_args!("select i1 {less}, i64 {lt}, i64 {gt}"));
            let length = self.value(format_args!("select i1 {shorter}, i64 {lt}, i64 {gt}"));
            let length = self.value(format_args!("select i1 {same_size}, i64 0, i64 {length}"));
            self.line(format_args!("%v{} = select i1 {same}, i64 {length}, i64 {order}", v.0));
        }
        true
    }

    /// `text + more`, which takes over the text. If the text has no other owner and enough room, a
    /// few bytes are written right after it.
    pub fn text_add(&mut self, v: Val, which: Routine, list: &[Val], args: &[String]) {
        let (more, is_ascii) = match (which, self.f.op(list[1])) {
            (Routine::TextPush, _) => {
                let byte = self.value(format_args!("trunc i64 {} to i8", args[1]));
                let is_ascii = (!self.range(list[1]).within(Range::new(0, 127)))
                    .then(|| self.value(format_args!("icmp ult i64 {}, 128", args[1])));
                (Short { size: 1, bits: 8, value: byte, characters: 1 }, is_ascii)
            }
            (_, Op::Text(text)) if (1..=8).contains(&self.f.texts[text as usize].len()) => {
                let text = &self.f.texts[text as usize];
                let mut bytes = [0; 8];
                bytes[..text.len()].copy_from_slice(text.as_bytes());
                let bits = 8 * text.len().next_power_of_two() as u32;
                let value = u64::from_le_bytes(bytes).to_string();
                (Short { size: text.len(), bits, value, characters: text.chars().count() }, None)
            }
            _ => {
                if self.is_growing(list[0]) {
                    self.write_back(list[0]);
                }
                let result = self.runtime(v, which, args);
                self.same(v, &result);
                if self.is_growing(v) {
                    let known = self.load_known(&result, self.growing.is_ours(v));
                    self.note_known(v, &known);
                }
                return;
            }
        };
        // If so, there is only room if the text has no other owner, and that needs no test.
        let is_ours = self.growing.is_ours(list[0]) && self.is_growing(list[0]);
        let (text, known) = (&args[0], self.look_at(list[0], false));
        let [header, sizes, letters, length_note] =
            [place::HEADER, place::SIZES, place::LETTERS, Part::Length as u32].map(|p| self.constants.memory_note(p));
        // No text comes close to the size where these sums would be too large.
        let size = self.value(format_args!("add nuw nsw i64 {}, {}", known.size, more.size));
        let end = match more.bits as usize / 8 {
            written if written == more.size => size.clone(),
            written => self.value(format_args!("add nuw nsw i64 {}, {written}", known.size)),
        };
        let mut test = self.value(format_args!("icmp ule i64 {end}, {}", known.room));
        if !is_ours {
            let owners = self.value(format_args!("load i64, ptr {text}, !tbaa !{header}"));
            let is_only = self.value(format_args!("icmp eq i64 {owners}, 1"));
            test = self.value(format_args!("and i1 {is_only}, {test}"));
        }
        if let Some(is_ascii) = is_ascii {
            test = self.value(format_args!("and i1 {test}, {is_ascii}"));
        }
        let [fast, slow, after] = ["room", "grow", "after"].map(|label| self.new_label(label));
        self.line(format_args!("br i1 {test}, label %{fast}, label %{slow}, !prof !1"));
        self.start(fast.clone());
        let bytes = self.field(text, layout::BYTES);
        let at = self.value(format_args!("getelementptr inbounds i8, ptr {bytes}, i64 {}", known.size));
        self.line(format_args!("store i{} {}, ptr {at}, align 1, !tbaa !{letters}", more.bits, more.value));
        let extra = match more.size - more.characters {
            0 => known.extra.clone(),
            extra => self.value(format_args!("add nuw nsw i64 {}, {extra}", known.extra)),
        };
        if !self.is_growing(v) {
            let (size_at, length_at) =
                (self.field(text, layout::SIZE), self.field(text, layout::PARTS[Part::Length as usize]));
            let length = self.value(format_args!("sub i64 {size}, {extra}"));
            let size = self.value(format_args!("trunc i64 {size} to i32"));
            self.line(format_args!("store i32 {size}, ptr {size_at}, !tbaa !{sizes}"));
            self.line(format_args!("store i64 {length}, ptr {length_at}, !tbaa !{length_note}"));
        }
        self.line(format_args!("br label %{after}"));
        self.start(slow);
        if self.is_growing(list[0]) {
            self.write_back(list[0]);
        }
        let grown = self.rare_runtime(v, which, args);
        let new = self.is_growing(v).then(|| self.load_known(&grown, self.growing.is_ours(v)));
        let from = self.label.clone();
        self.line(format_args!("br label %{after}"));
        self.start(after);
        self.line(format_args!("%v{} = phi ptr [ {text}, %{fast} ], [ {grown}, %{from} ]", v.0));
        if let Some(new) = new {
            let old = Known { size, extra, room: known.room };
            for ((what, old), (_, new)) in old.all().into_iter().zip(new.all()) {
                self.line(format_args!("%v{}{what} = phi i64 [ {old}, %{fast} ], [ {new}, %{from} ]", v.0));
            }
        }
    }
}

//! Finds what takes longer than it looks: calls, memory, and going over many items.
//!
//! A cost is worth mentioning if the source doesn't show it, or if there is a cheaper way.

use crate::written;
use typhon_base::{Source, Span};
use typhon_ir::{Function, Layout, Op, Routine, Type, Val};
use typhon_lower::Program;

pub fn costs(source: &Source, program: &Program, ir: &Function) -> Vec<(Span, String)> {
    let mut found: Vec<(Span, String)> = vec![];
    let fails = failing(ir);
    for v in ir.all_blocks().filter(|block| !fails[block.0 as usize]).flat_map(|block| ir.body(block)) {
        if copies_nothing(ir, v) {
            continue;
        }
        let text = match ir.op(v) {
            Op::Call(callee, _) if program.is_step(callee) => format!("goes on with `{}`", program.full_name(callee)),
            // What nobody can write is a part of waiting.
            Op::Call(callee, _) if program.name(callee).ends_with(' ') => continue,
            Op::Call(callee, _) => format!("calls `{}`", program.full_name(callee)),
            Op::Huge(_) => "needs more than 64 bits, so from here on every int of this function takes longer".into(),
            Op::Runtime(routine, args) => match cost(program, ir, routine, ir.list(args), ir.ty(v)) {
                Some(text) => text.into(),
                None => continue,
            },
            _ => continue,
        };
        let Some(span) = written(source, ir, ir.places[v.0 as usize]) else { continue };
        // Filling a new object is a part of making it.
        let new = found.iter_mut().find(|(at, text)| *at == span && NEW.contains(&text.as_str()));
        match (new, ir.op(v)) {
            (Some((_, made)), Op::Runtime(routine, args)) if routine.makes_place() => {
                if ir.depth(ir.home(v)) > ir.depth(ir.home(ir.list(args)[0])) {
                    made.push_str(", and looks up every key");
                }
            }
            _ => found.push((span, text)),
        }
    }
    found
}

const NEW: [&str; 2] = ["makes a set", "makes a dictionary"];

/// The blocks that always end with an exception. Their cost hardly matters.
fn failing(ir: &Function) -> Vec<bool> {
    use Routine::*;
    let raises = |v: Val| {
        matches!(
            ir.op(v),
            Op::Runtime(Fail | Throw | Again | NoKey | NotTrue | NotOneLetter | MathDomain | NotAsMany | WrongCount, _)
        )
    };
    let mut fails = vec![false; ir.blocks.len()];
    for block in ir.all_blocks().collect::<Vec<_>>().into_iter().rev() {
        let mut next = ir.block(block).end.targets().map(|to| to.block).peekable();
        let goes_on = next.peek().is_none() || next.any(|to| to <= block || !fails[to.0 as usize]);
        fails[block.0 as usize] = !goes_on || ir.body(block).any(raises);
    }
    fails
}

/// Whether this adds to the end of a text that isn't needed afterwards. Such a text gets room for
/// more each time, so many small parts don't take longer than one large one.
fn copies_nothing(ir: &Function, v: Val) -> bool {
    let Op::Runtime(Routine::TextAdd | Routine::TextPush, args) = ir.op(v) else { return false };
    let first = ir.list(args)[0];
    let keeps = |other: Val| matches!(ir.op(other), Op::Runtime(Routine::Keep, args) if ir.list(args)[0] == first);
    !matches!(ir.op(first), Op::Text(_)) && !ir.body(ir.home(v)).take_while(|&other| other < v).any(keeps)
}

fn cost(program: &Program, ir: &Function, routine: Routine, args: &[Val], result: Type) -> Option<&'static str> {
    use Routine::*;
    // The layout of a list or a dictionary.
    let layout = |ty: Type| match ty {
        Type::Ref(shape) => program.layouts().get(shape.0 as usize),
        _ => None,
    };
    let is_float = |v: Val, value: f64| ir.op(v) == Op::Float(value);
    Some(match routine {
        PowerFloats | PowerPlain if is_float(args[1], 2.0) => {
            "calls C's `pow`, as Python does; `x * x` is faster, but its last digit can differ"
        }
        PowerFloats | PowerPlain => "calls C's `pow`, as Python does",
        RoundTo | RoundPlain => "rounds the exact digits, as Python does",
        PowerInts => "multiplies in a loop",
        FloorDivide | Remainder => "calls C's `fmod`, because rounding down is exact in Python",

        New | NewEmpty => "makes an object",
        ListNew | ListZeros => "makes a list",
        ListCopy => "copies the whole list",
        ListSlice => "copies these items into a new list",
        ListConcat => "copies both lists into a new one",
        ListRepeat => "makes a list and fills it",
        ListExtend => "copies all items of the other list",
        ListReplace => "moves all items that come after these",
        ListOpen | ListLast => "moves all items that come after this one",
        ListReverse => "goes over the whole list",
        ListSort | ListSortBy => "sorts the whole list",
        ListHasInt | ListHasWord | ListHasFloat | ListHasObject => {
            "looks at one item after the other; a `set` finds it at once"
        }
        ListSum => "adds one after the other, to keep track of what rounding loses, as Python does",
        Equal | InOrder => "compares everything that is in the two",

        MapNew if matches!(layout(result), Some(Layout::Set(_))) => "makes a set",
        MapNew => "makes a dictionary",
        MapFindInt | MapFindRaw | MapFindText | MapFindParts => "looks up a key",
        MapPlaceInt | MapPlaceRaw | MapPlaceText | MapPlaceParts => "looks up a key",
        MapTakeInt | MapTakeRaw | MapTakeText | MapTakeParts => "looks up a key",
        MapFindObject | MapPlaceObject | MapTakeObject | MapFindOther | MapTakeOther => {
            "looks up a key by everything that is in it"
        }
        MapCopy => "copies everything that is in it",
        MapMerge | SetReduce | SetCompare => "looks up every key of the other one",
        SetCombine => "makes a set, and looks up every key",

        TextAdd | TextEnd | TextRepeat | TextSlice | TextWithoutStart | TextWithoutEnd => "makes a text",
        TextStrip | TextUpper | TextLower | TextFold | TextSwap | TextTitle | TextCapitalize | TextPad | TextZeros
        | TextTabs | TextReplace => "makes a text",
        TextJoin => "makes a text, once it knows how long all of them are",
        TextSplit | TextSplitLast | TextLines | ErrorArguments => "makes a list and a text for each part",
        TextPartition => "makes three texts",
        TextFind | TextFindLast | TextCount | TextHas => "searches the text",
        _ => return None,
    })
}

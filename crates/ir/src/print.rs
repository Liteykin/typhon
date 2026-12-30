//! The IR as text, for reading what the compiler did.

use crate::{Binary, End, Function, List, Op, Order, Part, Slot, Target, Type, Unary, Val};
use std::fmt::{Display, Formatter, Result};

impl Display for Val {
    fn fmt(&self, out: &mut Formatter) -> Result {
        write!(out, "%{}", self.0)
    }
}

impl Display for Order {
    fn fmt(&self, out: &mut Formatter) -> Result {
        out.write_str(["==", "!=", "<", "<=", ">", ">="][*self as usize])
    }
}

impl Display for Slot {
    fn fmt(&self, out: &mut Formatter) -> Result {
        if self.width > 1 { write!(out, ".{}", self.at) } else { Ok(()) }
    }
}

impl Binary {
    pub fn symbol(self) -> &'static str {
        // An exclamation mark means that the result may not fit, or that the operation can stop the
        // program.
        let plain = ["+", "-", "*", "/", "rem", "&", "|", "^", "<<", ">>"];
        let others = ["+!", "-!", "*!", "<<!", ">>!", "//!", "//", "%", "ratio", "quotient"];
        plain.into_iter().chain(others).nth(self as usize).expect("every operation has a symbol")
    }
}

impl Function {
    fn values(&self, list: List) -> String {
        self.list(list).iter().map(|v| v.to_string()).collect::<Vec<_>>().join(", ")
    }

    fn target(&self, target: Target) -> String {
        match target.args.len {
            0 => format!("b{}", target.block.0),
            _ => format!("b{}({})", target.block.0, self.values(target.args)),
        }
    }
}

impl Display for Function {
    fn fmt(&self, out: &mut Formatter) -> Result {
        let live = crate::live(self);
        write!(out, "fn {}", self.name)?;
        self.returns.map_or(Ok(()), |ty| write!(out, " -> {ty}"))?;
        writeln!(out, " {{")?;
        for block in self.all_blocks() {
            if block.0 > 0 && self.block(block).end == End::Never && self.body(block).next().is_none() {
                continue;
            }
            let params: Vec<String> = self.params(block).map(|p| format!("{p}: {}", self.ty(p))).collect();
            match params.len() {
                0 => writeln!(out, "b{}:", block.0)?,
                _ => writeln!(out, "b{}({}):", block.0, params.join(", "))?,
            }
            for v in self.body(block).filter(|v| live[v.0 as usize]) {
                write!(out, "  ")?;
                if self.ty(v) != Type::Nothing {
                    write!(out, "{v} = ")?;
                }
                match self.op(v) {
                    Op::Param | Op::Gone => writeln!(out, "nothing")?,
                    Op::Int(value) => writeln!(out, "{value}")?,
                    Op::Float(value) => writeln!(out, "{value:?}")?,
                    Op::Bool(value) => writeln!(out, "{value}")?,
                    Op::Huge(text) => writeln!(out, "{}", self.texts[text as usize])?,
                    Op::Whole(shape) => writeln!(out, "whole {}", shape.0)?,
                    Op::Text(text) => writeln!(out, "{:?}", self.texts[text as usize])?,
                    Op::Table(table) => writeln!(out, "table of {} bytes", self.tables[table as usize].len())?,
                    Op::Taken(index) => writeln!(out, "taken {index}")?,
                    Op::Wide(callee, args, _) => writeln!(out, "call wide f{callee}({})", self.values(args))?,
                    Op::Binary(op, a, b) => writeln!(out, "{a} {} {b}", op.symbol())?,
                    Op::Unary(op, a) => match op {
                        Unary::IntToFloat => writeln!(out, "float {a}")?,
                        Unary::BoolToInt => writeln!(out, "int {a}")?,
                        Unary::Not => writeln!(out, "not {a}")?,
                        Unary::Negate => writeln!(out, "-{a}")?,
                        Unary::Absolute => writeln!(out, "abs {a}")?,
                        Unary::CheckedAbsolute => writeln!(out, "abs! {a}")?,
                        Unary::BitLength => writeln!(out, "bits {a}")?,
                        Unary::BitCount => writeln!(out, "ones {a}")?,
                        Unary::Truncate => writeln!(out, "int {a}")?,
                        Unary::CheckedTruncate => writeln!(out, "int! {a}")?,
                        Unary::Nearest => writeln!(out, "nearest {a}")?,
                        Unary::Floor => writeln!(out, "floor {a}")?,
                        Unary::IntToWord => writeln!(out, "word {a}")?,
                        Unary::WordToInt => writeln!(out, "int {a}")?,
                        Unary::IsSmall => writeln!(out, "is small {a}")?,
                        Unary::Root => writeln!(out, "root {a}")?,
                        Unary::Moved => writeln!(out, "take {a}")?,
                        Unary::Known => writeln!(out, "known {a}")?,
                    },
                    Op::Compare(order, a, b) => writeln!(out, "{a} {order} {b}")?,
                    Op::CompareMixed(order, a, b) => writeln!(out, "exactly {a} {order} {b}")?,
                    Op::Select(test, a, b) => writeln!(out, "{a} if {test} else {b}")?,
                    Op::Check(test, failure, _) => writeln!(out, "check {test} else {failure:?}")?,
                    Op::Load(global) => writeln!(out, "global {global}")?,
                    Op::Store(global, a) => writeln!(out, "global {global} = {a}")?,
                    Op::Call(callee, args) => writeln!(out, "call f{callee}({})", self.values(args))?,
                    Op::Runtime(routine, args) => writeln!(out, "runtime {routine:?}({})", self.values(args))?,
                    Op::Null => writeln!(out, "none")?,
                    Op::Get(object, offset) => writeln!(out, "{object}[{offset}]")?,
                    Op::Set(object, offset, a) => writeln!(out, "{object}[{offset}] = {a}")?,
                    Op::Part(part, list) => {
                        let name = ["items", "length", "room", "used", "version"][part as usize];
                        debug_assert!(part != Part::Items || self.ty(v) == Type::Address);
                        writeln!(out, "{name} of {list}")?;
                    }
                    Op::SetLength(list, length) => writeln!(out, "length of {list} = {length}")?,
                    Op::At(items, index, slot) => writeln!(out, "{items}[{index}]{slot}")?,
                    Op::Put(items, index, a, slot) => writeln!(out, "{items}[{index}]{slot} = {a}")?,
                    Op::Group(args) => writeln!(out, "({})", self.values(args))?,
                    Op::Field(a, part) => writeln!(out, "{a}.{part}")?,
                    Op::Give(part, a) => writeln!(out, "also return {a} as {part}")?,
                    Op::Extra(part) => writeln!(out, "also returned {part}")?,
                    Op::Within(index, length) => writeln!(out, "{index} within {length}")?,
                    Op::Failed(a) => writeln!(out, "{a} failed")?,
                    Op::Print(text) => writeln!(out, "print {:?}", self.texts[text as usize])?,
                }
            }
            match self.block(block).end {
                End::Jump(to) => writeln!(out, "  jump {}", self.target(to))?,
                End::Branch(test, yes, no) => {
                    writeln!(out, "  if {test} {} else {}", self.target(yes), self.target(no))?;
                }
                End::Return(Some(value)) => writeln!(out, "  return {value}")?,
                End::Return(None) => writeln!(out, "  return")?,
                End::Never => writeln!(out, "  never")?,
                End::Open => writeln!(out, "  (open)")?,
            }
        }
        writeln!(out, "}}")
    }
}

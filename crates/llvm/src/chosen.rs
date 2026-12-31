//! What an object does depending on its class.
//!
//! LLVM likes to calculate what two ways give, and to pick one result after that. If one of them
//! takes long, everything that goes on with the result waits for it each time. The processor is
//! good at guessing which class comes next, so these ways stay apart.

use typhon_ir::layout::SHAPE;
use typhon_ir::{Binary, Block, End, Function, Op, Type, Val};

/// The blocks that only run for some classes, and calculate more than one gets for free.
pub fn chosen(f: &Function) -> Vec<Block> {
    let mut chosen = vec![];
    for block in f.all_blocks() {
        if let End::Branch(test, yes, no) = f.block(block).end
            && is_about_shape(f, test)
        {
            chosen.extend([yes.block, no.block].into_iter().filter(|&way| takes_long(f, way)));
        }
    }
    chosen
}

/// Whether a test looks at the shape of an object.
fn is_about_shape(f: &Function, test: Val) -> bool {
    let Op::Compare(_, shape, _) = f.op(test) else { return false };
    let Op::Binary(Binary::Shr, header, by) = f.op(shape) else { return false };
    matches!((f.op(header), f.op(by)), (Op::Get(_, 0), Op::Int(SHAPE)))
}

/// Whether a block multiplies or divides. Those take several times as long as the rest.
fn takes_long(f: &Function, block: Block) -> bool {
    f.body(block).any(|v| match f.op(v) {
        Op::Binary(op, a, _) => {
            use Binary::*;
            f.ty(a) == Type::Float
                || matches!(op, Mul | CheckedMul | Div | Rem | FloorDiv | CheckedFloorDiv | Mod | Ratio | Quotient)
        }
        _ => false,
    })
}

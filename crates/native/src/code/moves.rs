//! Moves several values at the same time, as if each came from where it was before.

use super::{Class, Code, Constant, Inst, Machine, NONE, Place, Register};

/// Where a value goes, and where it comes from.
pub type Move = (Place, Place);

/// The class that a register is for.
pub fn class_of(register: Register) -> Class {
    if register < 32 { Class::Int } else { Class::Float }
}

/// Writes instructions that do all of `moves`, in an order where none of them loses what another
/// one still needs. `moves` is empty afterwards. No two may go to the same place.
pub fn all<M: Machine>(moves: &mut Vec<Move>, from: u32, out: &mut Vec<Inst>) {
    moves.retain(|(to, from)| to != from);
    let mut one = |(to, place): Move| single::<M>(to, place, from, out);
    while !moves.is_empty() {
        let mut index = 0;
        let mut any = false;
        while index < moves.len() {
            let mut at = index;
            // Once a value has moved away, another one can take its place.
            loop {
                let (to, place) = moves[at];
                let is_ready = !matches!(place, Place::Constant(_)) || moves.iter().all(|m| is_constant(m.1));
                if !is_ready || moves.iter().any(|other| other.1 == to) {
                    break;
                }
                one((to, place));
                moves.swap_remove(at);
                any = true;
                match moves.iter().position(|other| other.0 == place) {
                    Some(next) => at = next,
                    None => break,
                }
            }
            index += 1;
        }
        if !any && let Some(&(_, place)) = moves.iter().find(|m| !is_constant(m.1)) {
            // What is left goes around in circles, so one of the values has to wait elsewhere.
            let spare = Place::Register(M::SPARE[Class::Int as usize]);
            one((spare, place));
            moves.iter_mut().filter(|m| m.1 == place).for_each(|m| m.1 = spare);
        }
    }
}

fn is_constant(place: Place) -> bool {
    matches!(place, Place::Constant(_))
}

/// One move. If neither place is a register, the value goes through the spare one for floats,
/// because a circle may use the other one. Constants come after all circles.
fn single<M: Machine>(to: Place, place: Place, from: u32, out: &mut Vec<Inst>) {
    let mut emit = |code, to, arg| out.push(Inst { code, to, args: [arg, NONE, NONE, NONE], number: 0, from });
    let through = match place {
        Place::Constant(Constant::Int(_) | Constant::Data(_)) => M::SPARE[Class::Int as usize],
        _ => M::SPARE[Class::Float as usize],
    };
    let register = match (place, to) {
        (Place::Register(register), _) => register,
        (_, Place::Register(register)) => register,
        _ => through,
    } as u32;
    match place {
        Place::Register(_) => {}
        Place::Stack(slot) => emit(Code::Reload(slot), register, NONE),
        Place::Constant(constant) => emit(Code::Constant(constant), register, NONE),
        Place::Pushed(_) => unreachable!("arguments are only written"),
    }
    match to {
        Place::Register(to) if to as u32 != register => emit(Code::Move, to as u32, register),
        Place::Register(_) => {}
        Place::Stack(slot) => emit(Code::Spill(slot), NONE, register),
        Place::Pushed(index) => emit(Code::Push(index), NONE, register),
        Place::Constant(_) => unreachable!("nothing can be moved there"),
    }
}

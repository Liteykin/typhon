//! Calls of an `Any`: which function it is, and whether the arguments have the types that it wants.

use crate::Constant;
use crate::build::Builder;
use typhon_check::{Supply, Ty, Types, supplies};
use typhon_ir::*;
use typhon_syntax::{Arg, ExprId, Sym};

/// The arguments of such a call, with the types that the checker found.
struct Given<'a> {
    args: &'a [Arg],
    values: Vec<Val>,
    types: Vec<Ty>,
    /// What the call returns, if that isn't always `None`.
    returns: Option<Type>,
}

impl Builder<'_, '_, '_> {
    /// `value(...)` for an `Any`
    pub fn call_unclear(&mut self, id: ExprId, value: Val, ty: Ty, args: &[Arg]) -> Option<Val> {
        let checked = self.program.checked;
        let returns = self.program.own_type(id);
        let given = Given {
            args,
            values: args.iter().map(|arg| self.value(arg.value)).collect(),
            types: args.iter().map(|arg| checked.ty(arg.value)).collect(),
            returns: (returns != Ty::None).then(|| self.program.machine(Some(returns))),
        };
        // A test can have ruled out some of the types that a variable has.
        let value = self.fit(value, self.program.machine(Some(ty)));
        self.by_type(value, ty, &mut |b, found| match found {
            // All functions look the same in there, so the object says which one it is.
            Some((object, first)) if checked.known.is_function(first) => {
                let shapes = b.functions_in(ty, object);
                if shapes.is_empty() {
                    return b.never(given.returns);
                }
                let of =
                    |class: u16| checked.known.classes[class as usize].method(Sym::CALL).expect("each function has it");
                b.by_shape(object, &shapes, &of, |b, function| b.call_with(object, function, &given))
            }
            Some((object, Ty::Class(class))) => {
                let tree = b.program.tree;
                // Classes without a `__call__` come after all functions.
                let count = tree.functions.len() as u32;
                let of = |class: u16| {
                    checked.known.classes[class as usize].method(Sym::CALL).unwrap_or(count + u32::from(class))
                };
                b.by_class(class, object, of, |b, function| match function.checked_sub(count) {
                    Some(class) => b.not_callable(tree.name(tree.classes[class as usize].name), &given),
                    None => b.call_with(object, function, &given),
                })
            }
            Some((_, Ty::ClassOf(_) | Ty::Type(_))) => b.refuse_call(&given),
            Some((_, ty)) => b.not_callable(b.program.plain_type_name(ty), &given),
            None => b.not_callable("NoneType", &given),
        })
    }

    /// The functions that a union can hold.
    pub fn functions_in(&self, ty: Ty, object: Val) -> Vec<u16> {
        let known = &self.program.checked.known;
        let mut shapes = vec![];
        for ty in known.alternatives(ty) {
            match ty {
                Ty::Function(number) => shapes.extend(self.takers(number, object)),
                Ty::Class(class) if known.is_function(ty) => {
                    shapes.extend(
                        known
                            .family(class)
                            .filter(|&class| self.program.is_made(class))
                            .map(|class| self.program.shape_of_class(class).0),
                    );
                }
                _ => {}
            }
        }
        shapes.sort_unstable();
        shapes.dedup();
        self.possible(object, shapes)
    }

    /// `object.__call__(...)`, where this function is that method.
    fn call_with(&mut self, object: Val, function: u32, given: &Given) -> Option<Val> {
        let (tree, checked) = (self.program.tree, self.program.checked);
        let signature = &checked.signatures[function as usize];
        let supplies = supplies(tree, function, given.args).filter(|_| !Types::is_each(signature.returns));
        let Some(supplies) = supplies else { return self.refuse_call(given) };
        // A plain function isn't the method of anything.
        let class = tree.functions[function as usize].class;
        let mut values = vec![];
        for (supply, &ty) in supplies.into_iter().zip(&signature.params[class.is_some() as usize..]) {
            values.push(match supply {
                Supply::Given(place) => Some(self.given_as(given, place, ty)),
                Supply::Default => None,
                Supply::Rest(places) => {
                    let item = checked.known.item(ty).expect("it is a list");
                    let items: Vec<Val> = places.into_iter().map(|place| self.given_as(given, place, item)).collect();
                    Some(self.list_of(self.program.machine(Some(ty)), &items))
                }
                Supply::Others => Some(self.map_of(self.program.machine(Some(ty)), None)),
            });
        }
        let values = self.complete(function, class.unwrap_or_default() as u16, object, &values);
        let result = self.call_function(function, &values);
        let returns = given.returns?;
        Some(match result {
            Some(result) if self.reachable => self.fit(result, returns),
            _ => self.zero(returns),
        })
    }

    /// An argument as the type of a parameter. The program stops if it has another one.
    fn given_as(&mut self, given: &Given, place: usize, wanted: Ty) -> Val {
        let (value, found) = (given.values[place], given.types[place]);
        let known = &self.program.checked.known;
        if known.fits(found, wanted) {
            return self.fit(value, self.program.machine(Some(wanted)));
        }
        if !known.fits(wanted, found) && !known.can_overlap(found, wanted) {
            let never = self.constant(Constant::Bool(false));
            self.check(never, Failure::OtherAny);
            return self.zero(self.program.machine(Some(wanted)));
        }
        self.cast_value(value, found, wanted, Failure::OtherAny)
    }

    fn refuse_call(&mut self, given: &Given) -> Option<Val> {
        self.fails(Failure::NotYet, "calling this kind of function as an `Any` is not supported yet");
        given.returns.map(|returns| self.zero(returns))
    }

    fn not_callable(&mut self, name: &str, given: &Given) -> Option<Val> {
        self.fails(Failure::WrongType, &format!("'{name}' object is not callable"));
        given.returns.map(|returns| self.zero(returns))
    }
}

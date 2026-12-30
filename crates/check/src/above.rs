//! What `super().name` reads: a property or a value of a class above. The way to write a call into
//! the place of an attribute also serves `del object.name` for a property.

use crate::Ty;
use crate::types::Member;
use crate::walk::Checker;
use typhon_base::Diagnostic;
use typhon_syntax::{Arg, Expr, ExprId, List, MethodKind, Sym, Tree};

/// What stands for such a read from the next look on.
pub(crate) enum Above {
    /// The call of a method: the one of a property, or the one that deletes it.
    Method(Sym),
    /// What the objects of the class with this name share.
    Shared(Sym),
}

impl Above {
    /// Writes it into the place of `super().name`.
    pub(crate) fn apply(self, tree: &mut Tree, id: ExprId) {
        let Expr::Attribute { object, .. } = tree[id] else { return };
        match self {
            Self::Method(name) => {
                let start = tree.args.len() as u32;
                tree.args.push(Arg { name: None, value: object });
                tree.exprs[id.index()] = Expr::Method { name, args: List { start, len: 1 } };
            }
            Self::Shared(class) => tree.exprs[object.index()] = Expr::Name(class),
        }
    }
}

impl Checker<'_, '_> {
    /// `super().name`
    pub(crate) fn read_above(&mut self, id: ExprId, object: ExprId, (class, name): (u16, Sym)) -> Ty {
        let base = self.out.known.classes[class as usize].base;
        let member = base.and_then(|base| self.out.known.classes[base as usize].member(name));
        let text = self.tree.symbols.name(name);
        let is_of_object = |base: u16, member: Member| match member {
            Member::Field(at) => self.out.known.classes[base as usize].fields[at as usize].default.is_none(),
            _ => false,
        };
        let Some((base, member)) = base.zip(member).filter(|&(base, member)| !is_of_object(base, member)) else {
            let title = format!("the base of `{}` has no attribute `{text}`", self.out.known.name(Ty::Class(class)));
            let problem = Diagnostic::new("E0303", title, self.member_span(object, name), "");
            self.report(match member {
                Some(_) => problem.help(format!("`self.{text}` belongs to the object")),
                None => problem,
            });
            return Ty::Unknown;
        };
        let above = match member {
            _ if self.descriptor(base, name).is_some() => None,
            Member::Method(function) => {
                (self.code_of(function).kind == MethodKind::Property).then_some(Above::Method(name))
            }
            Member::Shared(_) => Some(Above::Shared(self.tree.classes[base as usize].name.sym)),
            Member::Field(_) => None,
        };
        match above {
            Some(above) => {
                self.lessons.above.push((id, above));
                self.lessons.is_new = true;
            }
            None => {
                let what = format!("reading `{text}` through `super()` is");
                let problem = Diagnostic::unsupported(&what, self.tree.span(id));
                self.report(problem.help("a call of a method, a property and a value of the class work"));
            }
        }
        Ty::Unknown
    }
}

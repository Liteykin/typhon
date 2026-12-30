//! `f(*items)`: arguments that something else has. A tuple says how many there are. A list only
//! does while the program runs, so its items have to fit any of the parameters that they reach.

use crate::walk::Checker;
use crate::{Kind, Ty};
use typhon_base::Diagnostic;
use typhon_syntax::{Arg, Builtin, Expr, ExprId, Given, Name, Param, Sym};

impl Checker<'_, '_> {
    /// What each part of `*items` is, if it is known how many there are.
    pub(crate) fn spread_parts(&mut self, id: ExprId, items: ExprId) -> Option<Vec<Ty>> {
        let ty = self.settle(items);
        if let Some(parts) = self.out.known.parts(ty) {
            return Some(parts.to_vec());
        }
        if ty != Ty::Unknown {
            let what = format!("unpacking {} into this call is", self.a(ty));
            let problem = Diagnostic::unsupported(&what, self.tree.span(id));
            self.report(problem.help("only a tuple certainly has the right number of items"));
        }
        None
    }

    /// Whether the number of items in `*items` is only known while running.
    pub(crate) fn is_open_spread(&mut self, items: ExprId) -> bool {
        let ty = self.settle(items);
        ty != Ty::Unknown && self.out.known.parts(ty).is_none()
    }

    /// Gives the items of a list to all parameters from `first` on, up to one that has its name in
    /// the call. Returns where that is.
    pub(crate) fn give_items(
        &mut self,
        arg: ExprId,
        (params, types): (&[Param], &[Ty]),
        first: usize,
        others: &[Arg],
    ) -> usize {
        let tree = self.tree;
        let is_named = |p: &Param| {
            let is_it = |name: Name| tree.symbols.look_same(name.sym, p.name.sym);
            p.given == Given::ByPlaceOrName && others.iter().any(|other| other.name.is_some_and(is_it))
        };
        let by_place = |p: &&Param| matches!(p.given, Given::ByPlaceOrName | Given::ByPlace);
        let places = params.iter().take_while(by_place).count();
        let end = (first..places).find(|&p| is_named(&params[p])).unwrap_or(places);
        let item = self.value_or_items(arg);
        if item == Ty::Unknown {
            return end;
        }
        // Lowering asks for the whole list.
        self.out.types[arg.index()] = self.out.known.list_of(item);
        let mut unsupported = None;
        if others.first().is_some_and(|other| other.name.is_none()) {
            unsupported = Some("an argument after this one is");
        } else if params.iter().any(|p| p.given == Given::Others)
            && params[first..end].iter().any(|p| p.default.is_some())
        {
            unsupported = Some("giving a list to parameters with a default, next to `**`, is");
        }
        if let Some(what) = unsupported {
            self.report(Diagnostic::unsupported(what, tree.span(arg)));
        }
        for (param, &wanted) in params[first..end].iter().zip(&types[first..end]) {
            if self.clues.is_some() && param.ty.is_none() {
                self.note_part(param, item, arg);
            } else if self.learn_part(wanted, item) {
                // The next look knows it.
            } else if !self.out.known.fits(item, wanted) || self.view_of(param).is_some() {
                self.wrong_part(param, wanted, item, arg);
            }
        }
        if let Some(rest) = params.get(end).filter(|p| p.given == Given::Rest) {
            let wanted = self.out.known.item(types[end]).unwrap_or(Ty::Unknown);
            if self.clues.is_some() && rest.ty.is_none() {
                self.note_part(rest, item, arg);
            } else if item != wanted && wanted != Ty::Unknown {
                self.wrong_part(rest, wanted, item, arg);
            }
        }
        end
    }

    /// A list only fills in for defaults that are the same whichever function is called.
    pub(crate) fn defaults_are_known(&mut self, function: u32, params: &[Param], args: &[Arg]) {
        let has_default = |p: &Param| p.default.is_some() && matches!(p.given, Given::ByPlaceOrName | Given::ByPlace);
        // That is what `give_items` leaves behind.
        let is_list = |arg: &&Arg| self.is_spread(arg) && matches!(self.out.types[arg.value.index()], Ty::List(_));
        let Some(list) = args.iter().find(is_list).filter(|_| params.iter().any(has_default)) else { return };
        let code = &self.tree.functions[function as usize];
        let known = &self.out.known;
        let can_differ = |class: u32| {
            let name = code.name.sym;
            code.name.sym != Sym::DUNDER_INIT
                && known.family(class as u16).any(|c| known.classes[c as usize].method(name) != Some(function))
        };
        if code.inner.is_some() || code.class.is_some_and(can_differ) {
            let what = "giving a list to parameters whose defaults are only known while running is";
            self.report(Diagnostic::unsupported(what, self.tree.span(list.value)));
        }
    }

    /// Whether an `object` or `Any` gets something from `*items` that it wasn't known to have.
    pub(crate) fn learn_part(&mut self, wanted: Ty, part: Ty) -> bool {
        let Some(name) = self.out.known.anything(wanted) else { return false };
        let is_new = !self.out.known.fits(part, wanted);
        if is_new {
            self.out.known.alternatives(part).into_iter().for_each(|ty| self.learn_anything(name, ty));
        }
        is_new
    }

    /// Reports something in `*items` that a parameter can't take.
    pub(crate) fn wrong_part(&mut self, param: &Param, wanted: Ty, part: Ty, arg: ExprId) {
        let tree = self.tree;
        let title = format!("`{}` has to be {}", tree.name(param.name), self.a(wanted));
        let label = format!("this gives {}", self.a(part));
        let problem = Diagnostic::new("E0201", title, tree.span(arg), label);
        self.report(problem.also(tree.name_span(param.name), "declared here"));
    }

    /// `max(a, *more)`: the largest of what would be in the list `[a, *more]`.
    pub(crate) fn best_of_spread(&mut self, id: ExprId, builtin: Builtin, args: &[Arg]) -> Ty {
        let items: Vec<_> = args.iter().map(|arg| (arg.value, self.value_or_items(arg.value))).collect();
        let title = format!("`{}` needs values of one type", builtin.name());
        let ty = self.agree(&items, &title);
        if ty == Ty::Unknown {
            return ty;
        }
        if !self.have_order(ty, ty) {
            self.report(self.no_order(id, ty, ""));
            return Ty::Unknown;
        }
        if let ([_], true) = (args, ty == Ty::Str || self.out.known.kind(ty).is_some_and(|kind| kind != Kind::Tuple)) {
            let what = format!("`{}` of texts or lists that might be only one is", builtin.name());
            let star = self.tree.span(args[0].value);
            let problem = Diagnostic::unsupported(&what, star);
            let edit = vec![(typhon_base::Span::new(star.lo, star.lo + 1), String::new())];
            self.report(problem.fix("it takes them in one piece too", edit));
            return Ty::Unknown;
        }
        let ty = self.out.known.widened(ty);
        self.out.known.list_of(ty);
        self.ask_order(id, ty, if builtin == Builtin::Min { Sym::LT } else { Sym::GT });
        ty
    }

    /// Whether an argument is `*items`.
    pub(crate) fn is_spread(&self, arg: &Arg) -> bool {
        matches!(self.tree[arg.value], Expr::Spread(_))
    }
}

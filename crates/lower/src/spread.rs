//! `f(*items)`, for something whose length is only known while running. One test says whether the
//! items are enough and not too many. What Python says otherwise is known before.

use crate::build::Builder;
use crate::calls::Callee;
use typhon_ir::{Binary, End, Op, Order, Part, Routine, Type, Val};
use typhon_syntax::{Arg, Builtin, Expr, ExprId, Given, Param};

impl Builder<'_, '_, '_> {
    /// Gives the items of a list to the parameters from `first` on, up to one that has a value
    /// already because the call names it, or to all that are left.
    pub fn give_items(
        &mut self,
        callee: Callee,
        params: &[Param],
        (list, first): (Val, usize),
        values: &mut [Option<Val>],
    ) {
        let options = self.options;
        let by_place = |p: &&Param| matches!(p.given, Given::ByPlaceOrName | Given::ByPlace);
        let places = params.iter().take_while(by_place).count();
        let end = (first..places).find(|&place| values[place].is_some()).unwrap_or(places);
        let rest = params.get(end).filter(|p| p.given == Given::Rest);
        // What the list doesn't have can be in the dictionary after a `**`.
        let is_needed = |p: &&Param| p.default.is_none() && options.is_none();
        let needed: Vec<&Param> = params[first..end].iter().filter(is_needed).collect();
        let lines = self.what_python_says(callee, params, values, end, &needed);
        self.has_count(list, needed.len(), rest.is_none().then_some(end - first), lines, first + self.hidden(callee));
        for (index, param) in params[first..end].iter().enumerate() {
            let place = self.int(index as i64);
            values[first + index] = Some(match param.default {
                None if options.is_none() => self.item(list, place),
                default => {
                    let ty = self.program.type_of_param(param);
                    let length = self.part(Part::Length, list);
                    let is_there = self.compare_ints(Order::Gt, length, place);
                    let item = |b: &mut Self| {
                        let item = b.item(list, place);
                        b.fit(item, ty)
                    };
                    self.either(is_there, item, |b| {
                        let default = default.map(|default| b.value_of_default(default));
                        let value = b.left_out(params, first + index, None, default);
                        b.fit(value, ty)
                    })
                }
            });
        }
        if let Some(rest) = rest {
            let ty = self.program.type_of_param(rest);
            let bounds = [(end - first) as i64, i64::MAX].map(|bound| self.int(bound));
            values[end] = Some(self.rest_of(list, bounds, ty));
        }
    }

    /// Makes sure that the names in the dictionary after a `**` are those of parameters without a
    /// value, and that all of them have one then. Some get theirs from a list, up to its end.
    pub fn names_fit(&mut self, callee: Callee, params: &[Param], values: &[Option<Val>], list: Option<(Val, usize)>) {
        let Some(options) = self.options.as_mut().filter(|options| !options.fits) else { return };
        options.fits = true;
        let map = options.map;
        self.check_names(callee, params, (values, list), map);
    }

    /// Makes sure that what `**` gives to a function that has a `**` itself has all that it needs.
    pub fn has_needed(
        &mut self,
        callee: Callee,
        params: &[Param],
        (values, list): (&[Option<Val>], Option<(Val, usize)>),
        map: Val,
    ) {
        let is_needed =
            |(param, value): (&Param, &Option<Val>)| value.is_none() && param.default.is_none() && param.takes_name();
        if params.iter().zip(values).any(is_needed) {
            self.check_names(callee, params, (values, list), map);
        }
    }

    fn check_names(
        &mut self,
        callee: Callee,
        params: &[Param],
        (values, list): (&[Option<Val>], Option<(Val, usize)>),
        map: Val,
    ) {
        let mut text = self.name_of_callee(callee);
        text.push('\n');
        if let Some((_, first)) = list.filter(|_| params.iter().all(|param| param.given != Given::Rest)) {
            text += &format!("{} {}", first + self.hidden(callee), self.takes(callee, params));
        }
        let first = list.map_or(usize::MAX, |list| list.1);
        for (index, (param, value)) in params.iter().zip(values).enumerate() {
            let what = match (param.given, param.default.is_none()) {
                (Given::ByPlace, _) => '/',
                (Given::ByPlaceOrName, _) if value.is_some() => '*',
                (Given::ByPlaceOrName, is_needed) if index >= first => ['0', '1'][is_needed as usize],
                (Given::ByPlaceOrName, is_needed) => [' ', '!'][is_needed as usize],
                (Given::ByName, _) if value.is_some() => '+',
                (Given::ByName, is_needed) => ['-', '='][is_needed as usize],
                (Given::Others, _) => '~',
                _ => continue,
            };
            text.extend(['\n', what]);
            text += self.program.tree.name(param.name);
        }
        let text = self.literal_text(&text);
        let count = match list {
            Some((list, _)) => self.part(Part::Length, list),
            None => self.int(0),
        };
        self.routine(Routine::NamesFit, &[map, text, count], Type::Nothing);
    }

    /// How many parameters get something that isn't an argument, such as `self`.
    fn hidden(&self, callee: Callee) -> usize {
        match callee {
            Callee::Function(function) => {
                let code = &self.program.tree.functions[function as usize];
                (code.class.is_some() && code.kind != typhon_syntax::MethodKind::Static) as usize
            }
            Callee::Init(_) => 1,
        }
    }

    /// The message for each number of items below what is `needed`, and then the one for too many,
    /// with a `#` for how many arguments there are.
    fn what_python_says(
        &self,
        callee: Callee,
        params: &[Param],
        values: &[Option<Val>],
        end: usize,
        needed: &[&Param],
    ) -> String {
        let tree = self.program.tree;
        let name = self.name_of_callee(callee);
        let mut lines: Vec<String> = (0..needed.len())
            .map(|count| {
                let missing: Vec<String> = needed[count..].iter().map(|p| format!("'{}'", tree.name(p.name))).collect();
                let (last, before) = missing.split_last().expect("there is at least one");
                let all = match before {
                    [] => last.clone(),
                    [one] => format!("{one} and {last}"),
                    _ => format!("{}, and {last}", before.join(", ")),
                };
                let s = if missing.len() == 1 { "" } else { "s" };
                format!("{name}() missing {} required positional argument{s}: {all}", missing.len())
            })
            .collect();
        let is_by_place = |p: &&Param| matches!(p.given, Given::ByPlaceOrName | Given::ByPlace);
        let places = params.iter().take_while(is_by_place).count();
        if end < places {
            lines.push(format!("{name}() got multiple values for argument '{}'", tree.name(params[end].name)));
            return lines.join("\n");
        }
        let takes = self.takes(callee, params);
        let by_name =
            params.iter().zip(values).filter(|(p, value)| p.given == Given::ByName && value.is_some()).count();
        let more = match by_name {
            0 => String::new(),
            1 => " positional arguments (and 1 keyword-only argument)".into(),
            n => format!(" positional arguments (and {n} keyword-only arguments)"),
        };
        lines.push(format!("{name}() {takes} but #{more} were given"));
        lines.join("\n")
    }

    /// How many arguments without a name a function takes.
    fn takes(&self, callee: Callee, params: &[Param]) -> String {
        let is_by_place = |p: &&Param| matches!(p.given, Given::ByPlaceOrName | Given::ByPlace);
        let by_place: Vec<&Param> = params.iter().take_while(is_by_place).collect();
        let most = by_place.len() + self.hidden(callee);
        let least = most - by_place.iter().filter(|p| p.default.is_some()).count();
        match (least == most, most) {
            (true, 1) => "takes 1 positional argument".into(),
            (true, _) => format!("takes {most} positional arguments"),
            _ => format!("takes from {least} to {most} positional arguments"),
        }
    }

    /// The name that Python has for it in messages.
    fn name_of_callee(&self, callee: Callee) -> String {
        match callee {
            Callee::Function(function) => self.program.full_name(function),
            Callee::Init(class) => {
                let tree = self.program.tree;
                format!("{}.__init__", tree.name_of_class(tree.classes[class as usize].name))
            }
        }
    }

    /// Raises a `TypeError` if a list has fewer items than `least`, or more than `most`. Then
    /// `before` arguments came before them.
    fn has_count(&mut self, list: Val, least: usize, most: Option<usize>, lines: String, before: usize) {
        let length = self.part(Part::Length, list);
        let mut tests = vec![];
        if most == Some(least) {
            let count = self.int(least as i64);
            tests.push(self.compare_ints(Order::Eq, length, count));
        } else {
            if least > 0 {
                let least = self.int(least as i64);
                tests.push(self.compare_ints(Order::Ge, length, least));
            }
            if let Some(most) = most {
                let most = self.int(most as i64);
                tests.push(self.compare_ints(Order::Le, length, most));
            }
        }
        let holds = match tests[..] {
            [] => return,
            [one] => one,
            [one, other, ..] => self.emit(Op::Binary(Binary::And, one, other), Type::Bool),
        };
        let (wrong, go_on) = (self.new_block(), self.new_block());
        self.end(End::Branch(holds, self.target(go_on), self.target(wrong)));
        self.start(wrong);
        let (lines, before) = (self.literal_text(&lines), self.int(before as i64));
        let args = self.list(&[lines, length, before]);
        self.emit(Op::Runtime(Routine::WrongCount, args), Type::Nothing);
        self.end(End::Never);
        self.start(go_on);
    }

    /// `max(a, *more)`
    pub fn best_of_spread(&mut self, id: ExprId, builtin: Builtin, args: &[Arg]) -> Val {
        let checked = self.program.checked;
        let (item, list) = (self.program.ty(id), checked.known.list_with(checked.ty(id)));
        let ty = self.program.forms.machine(checked, list);
        let list = match args {
            [Arg { value, .. }] if let Expr::Spread(items) = self.program.tree[*value] => self.as_items(items, ty),
            _ => {
                let ids: Vec<_> = args.iter().map(|arg| arg.value).collect();
                self.literal(ty, &ids)
            }
        };
        let certain = args.iter().filter(|arg| !matches!(self.program.tree[arg.value], Expr::Spread(_))).count();
        if certain < 2 {
            let name = builtin.name();
            let kind = checked.known.name(checked.ty(args[0].value));
            let one = format!("'{kind}' object is not iterable");
            self.has_count(list, 2, None, format!("{name} expected at least 1 argument, got 0\n{one}"), 0);
        }
        let best = self.best(builtin, list, None);
        self.fit(best, item)
    }
}

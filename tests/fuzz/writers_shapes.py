"""A writer of random typed programs with `match`, `**options`, `tuple[int, ...]` and type parameters."""

import re

from writers import CALLABLES, CLASSES, FUNCTIONS, HANDLERS, LISTS, TYPES, FunctionWriter

SHAPES = '''\
class Box[T]:
    def __init__(self, value: T, *more: T) -> None:
        self.value = value
        self.others: list[T] = [*more]
        self.next: Box[T] | None = None

    def put(self, value: T) -> T:
        old, self.value = self.value, value
        if len(self.others) < 9:
            self.others.append(old)
        return old

    def get(self, at: int) -> T:
        return self.others[at % len(self.others)] if self.others else self.value

    def mapped(self, f: Callable[[T], T]) -> Box[T]:
        return Box(f(self.value), *map(f, self.others))

    def joined(self, other: Box[T]) -> Box[T]:
        self.next = other
        return other if self.next.next is None else self.next.next

    def size(self) -> int:
        match self:
            case Box(next=None, others=[]):
                return 1
            case Box(next=Box(others=[_, *rest])):
                return 2 + len(rest)
            case _:
                return len(self.others)


def rows[T](*xs: T) -> tuple[T, ...]:
    return xs


def named(**xs: int) -> dict[str, int]:
    return xs


def total(first: int, *rest: int, by: int = 1, **more: int) -> int:
    return (first ^ len(rest)) + by - len(more) + sum(rest[:2]) + more.get("a", 0)


def swap[A, B](pair: tuple[A, B]) -> tuple[B, A]:
    a, b = pair
    return b, a


def every[A, B](f: Callable[[A], B], xs: list[A]) -> list[B]:
    return [f(x) for x in xs]


def pick[A](xs: tuple[A, ...], other: A) -> A:
    match xs:
        case ():
            return other
        case (*_, last):
            return last


'''
# More types by a short name.
KINDS = {
    "T1": "tuple[int, ...]",
    "T2": "tuple[D, ...]",
    "T3": "tuple[str, ...]",
    "P1": "tuple[int, str]",
    "P2": "tuple[D | None, float]",
    "O1": "dict[str, int]",
    "B1": "Box[int]",
    "B2": "Box[D]",
    "B3": "Box[str]",
}
INSIDE = {"T1": "int", "T2": "D", "T3": "str", "B1": "int", "B2": "D", "B3": "str"}
PARTS = {"P1": ["int", "str"], "P2": ["D | None", "float"]}
ROWS = ["T1", "T2", "T3"]
# The types whose values are clear without any context.
SURE = [ty for ty in KINDS if ty != "P2"]
# The attributes that patterns can test: those that also work by position, and all with their types.
FIELDS = {
    "D": (["x", "f", "xs", "b", "n"], {"x": "int", "f": "float", "xs": "list[int]", "b": "bool", "n": "D | None"}),
    "N": ([], {"v": "int", "next": "N | None", "kids": "list[N]", "fs": "list[float]"}),
    "V": (["x", "f"], {"x": "int", "f": "float"}),
    "W": (["v", "xs", "d"], {"v": "V", "xs": "list[int]", "d": "D | None"}),
    "S": ([], {"low": "int", "high": "int", "n": "N | None"}),
}
METHODS = {
    box: {
        "put": ([item], item),
        "get": (["int"], item),
        "joined": ([box], box),
        "size": ([], "int"),
        **({"mapped": ([f], box)} if f else {}),
    }
    for box, item, f in [("B1", "int", "F1"), ("B2", "D", None), ("B3", "str", "F7")]
}
# The types that a type parameter can stand for. Values of all of them can be printed and compared.
GIVEN = ["int", "float", "bool", "str", "D", "V", "list[int]", "T1", "P1"]


class ShapeWriter(FunctionWriter):
    attributes = FunctionWriter.attributes | {
        "B1": {"value": "int", "others": "list[int]"},
        "B2": {"value": "D", "others": "list[D]"},
        "B3": {"value": "str"},
    }
    methods = FunctionWriter.methods | METHODS
    given = GIVEN

    def __init__(self, seed: int):
        super().__init__(seed)
        self.options: list[tuple[str, list[str], str]] = []
        self.generic: list[tuple[str, list[str], str]] = []
        # The parameter of the current generic function.
        self.thing = ""

    def program(self) -> str:
        code = super().program()
        assert code.startswith(FUNCTIONS + CLASSES + HANDLERS)
        rest = code.removeprefix(FUNCTIONS + CLASSES + HANDLERS)
        return FUNCTIONS + CLASSES + HANDLERS + SHAPES + rest

    def type(self) -> str:
        return self.r.choice([*KINDS]) if self.r.random() < 0.35 else super().type()

    def written(self, ty: str) -> str:
        return super().written(re.sub(r"\b[TPOB]\d\b", lambda found: KINDS[found[0]], ty))

    def shown(self, value: str, ty: str, scope: dict[str, str] | None = None) -> str:
        if ty[0] == "B":
            return f"{value}.value"
        return value if ty in KINDS or ty == "T" else super().shown(value, ty, scope)

    def set(self, name: str, ty: str, scope: dict[str, str], pad: str, depth: int) -> None:
        if ty not in KINDS:
            return super().set(name, ty, scope, pad, depth)
        is_new = self.declared.setdefault(name, ty) == ty and name not in scope and name not in self.foreign
        value = self.expr(ty, scope, depth)
        if ty in ROWS and self.r.random() < 0.5:
            # Only the context says that the tuple can have any length.
            items = [self.expr(INSIDE[ty], scope, 1) for _ in range(self.r.choice([0, 1, 2, 3]))]
            items += [f"*{value}"] if self.r.random() < 0.3 else []
            value = f"({', '.join(items)}{',' if len(items) == 1 else ''})"
        self.lines.append(f"{pad}{name}: {self.written(ty)} = {value}" if is_new else f"{pad}{name} = {value}")
        scope[name] = ty

    def function(self, name: str, scope: dict[str, str]) -> None:
        kind = self.r.random()
        if kind < 0.3:
            self.with_options(name.replace("f", "k"), scope, "")
        elif kind < 0.6:
            self.with_type(name.replace("f", "t"), scope)
        else:
            super().function(name, scope)

    def with_options(self, name: str, scope: dict[str, str], pad: str) -> None:
        """A function that takes any number of positional and keyword arguments."""
        r = self.r
        first, rest, by, more = (self.new_name("p") for _ in range(4))
        ty, returns = r.choice(["int", "int", "D"]), self.type()
        listed, names = [f"{first}: {ty}"], {first: ty}
        if r.random() < 0.7:
            listed.append(f"*{rest}: int")
            names[rest] = "T1"
        if r.random() < 0.5:
            default = self.without_sets(lambda: self.expr("int", scope, 1))
            listed.append(f"by: int = {default}" if rest in names else f"by: int = {r.randint(0, 9)}")
            names["by"] = "int"
        listed.append(f"**{more}: int")
        names[more] = "O1"
        self.lines.append(f"{pad}def {name}({', '.join(listed)}) -> {self.written(returns)}:")
        self.body(names, returns, scope, pad)
        self.options.append((name, [ty, "by" if "by" in names else "", rest if rest in names else ""], returns))

    def with_type(self, name: str, scope: dict[str, str]) -> None:
        """A function with a type parameter, which is called with several types."""
        r = self.r
        self.thing = self.new_name("p")
        params = {self.thing: "T"} | {
            self.new_name("p"): r.choice(["T", "list[T]", "int", "D"]) for _ in range(r.randint(0, 3))
        }
        returns = r.choice(["T", "T", "list[T]", "int", "bool"])
        listed = ", ".join(f"{n}: {self.written(t)}" for n, t in params.items())
        self.lines.append(f"def {name}[T]({listed}) -> {self.written(returns)}:")
        self.body(params, returns, scope, "")
        self.thing = ""
        self.generic.append((name, [*params.values()], returns))

    def body(self, params: dict[str, str], returns: str, scope: dict[str, str], pad: str) -> None:
        before = (self.foreign, self.yields, self.can_set, self.closing, self.of_module)
        if not self.level:
            self.of_module = set()
        self.foreign, self.yields, self.can_set, self.closing = {*scope}, None, True, 0
        self.level += 1
        inner = self.closed(scope) | params
        self.declared |= params
        for _ in range(self.r.randint(1, 4)):
            self.statement(inner, len(pad) // 4 + 1, False, returns, 2)
        self.lines.append(f"{pad}    return {self.expr(returns, inner, 2)}")
        self.level -= 1
        self.foreign, self.yields, self.can_set, self.closing, self.of_module = before

    def call_with_options(self, name: str, about: list[str], scope: dict[str, str], depth: int) -> str:
        r, e = self.r, lambda t: self.expr(t, scope, depth)
        args = [e(about[0])]
        if about[2]:
            args += r.choice([[], [e("int")], [e("int"), e("int")], [f"*{e('T1')}"], [e("int"), f"*{e('list[int]')}"]])
        if about[1] and r.random() < 0.5:
            args.append(f"by={e('int')}")
        kind = r.random()
        if kind < 0.7:
            # If two of them are also in the `**`, Typhon can name another one than Python.
            count = r.choice([0, 0, 1, 2, 3]) if kind < 0.65 else 1
            args += [f"{key}={e('int')}" for key in r.sample("abcxy", count)]
        if kind > 0.65:
            args.append(f"**{e('O1')}")
        return f"{name}({', '.join(args)})"

    def generic_call(self, ty: str, scope: dict[str, str], depth: int) -> str | None:
        """A call that returns this type because of the type that `T` stands for."""
        fitting = []
        for name, params, returns in self.generic:
            ways = self.given if "T" not in returns else [g for g in self.given if returns.replace("T", g) == ty]
            if returns.replace("T", "") == "list[]" or "T" in returns or returns == ty:
                fitting += [(name, params, g) for g in ways]
        if not fitting:
            return None
        name, params, given = self.r.choice(fitting)
        args = [self.expr(re.sub(r"\bT\b", given, p), scope, 0 if p != "T" else depth) for p in params]
        # The type of the first argument has to be clear without any context.
        if given in ("T1", "P1", "list[int]", "float"):
            known = [n for n, t in scope.items() if t == given and self.declared.get(n) == given]
            if not known:
                return None
            args[0] = self.r.choice(known)
        return f"{name}({', '.join(args)})"

    def statement(self, scope: dict[str, str], depth: int, loop: bool, returns: str | None, nest: int) -> None:
        r, pad = self.r, "    " * depth
        kind = r.random()
        if kind < 0.3 and nest:
            return self.match(scope, depth, loop, returns, nest)
        if kind < 0.36:
            return self.change_kind(scope, pad)
        if kind < 0.4 and self.options:
            name, about, of = r.choice(self.options)
            return self.lines.append(
                f"{pad}print({self.shown(self.call_with_options(name, about, scope, 2), of, scope)})"
            )
        if kind < 0.42 and nest and 0 < self.level < 3 and not self.thing:
            before = [*self.options]
            self.with_options(self.new_name("n"), self.closed(scope), pad)
            (name, about, of), self.options = self.options[-1], before
            return self.lines.append(
                f"{pad}print({self.shown(self.call_with_options(name, about, scope, 2), of, scope)})"
            )
        if kind < 0.45 and self.generic:
            ty = r.choice(["int", "bool", "str", "D", "list[int]"])
            if call := self.generic_call(ty, scope, 2):
                return self.lines.append(f"{pad}print({call})")
        super().statement(scope, depth, loop, returns, nest)

    def key(self, item: str, scope: dict[str, str]) -> str:
        before = self.options, self.generic
        if not scope:
            # A list has no items while it is sorted, and these functions could read it.
            self.options, self.generic = [], []
        text = super().key(item, scope)
        self.options, self.generic = before
        return text

    def change_kind(self, scope: dict[str, str], pad: str) -> None:
        r = self.r
        names = [n for n in self.mine(scope, len(pad) // 4, None) if scope[n] in KINDS and scope[n][0] != "P"]
        if not names:
            name = self.new_name()
            return self.set(name, r.choice([*KINDS]), scope, pad, 2)
        name = r.choice(names)
        ty, e = scope[name], lambda t: self.expr(t, scope, 2)
        if ty in ROWS:
            line = r.choice([f"{name} += ({e(INSIDE[ty])},)", f"{name} = {name}[:3] + {e(ty)}", f"{name} = {name}[1:]"])
        elif ty == "O1":
            key = r.choice(["'a'", "'b'", e("str")])
            line = r.choice(
                [
                    f"{name}[{key}] = {e('int')}",
                    f"{name} |= {e('O1')}",
                    f"{name}.update({e('O1')})",
                    f"{name}.pop({key}, 0)",
                ]
            )
        else:
            line = r.choice(
                [f"{name}.value = {e(INSIDE[ty])}", f"{name}.next = {e(ty)}", f"{name}.others.append({name}.value)"]
            )
        self.lines.append(f"{pad}{line}")

    def match(self, scope: dict[str, str], depth: int, loop: bool, returns: str | None, nest: int) -> None:
        r, pad = self.r, "    " * depth
        names = [n for n, t in scope.items() if self.can_match(t)]
        count = r.choice([1, 1, 1, 2])
        subjects, types = [], []
        for _ in range(count):
            if names and r.random() < 0.7:
                name = r.choice(names)
                subjects.append(name)
                types.append(scope[name])
            else:
                types.append(r.choice([*TYPES, "str", *(t for t in LISTS if "|" not in t), *SURE, "D", "V", "W"]))
                subjects.append(self.expr(types[-1], scope, 1))
        self.lines.append(f"{pad}match {', '.join(subjects)}:")
        # A variable that every branch sets can be read afterwards.
        after = self.new_name() if r.random() < 0.4 else None
        ty = r.choice(["int", "D", "str", "list[int]"])
        if after:
            self.declared[after] = ty
        is_last = False
        for number in range(r.randint(1, 4)):
            found: dict[str, str] = {}
            if count == 1:
                text, always = self.pattern(types[0], found, 2)
            else:
                parts = [self.pattern(t, found, 1) for t in types]
                text, always = ", ".join(p[0] for p in parts), all(p[1] for p in parts)
                text = f"({text})" if r.random() < 0.5 else text
            inner = scope | found
            self.declared |= found
            guard = f" if {self.condition(inner, 1)}" if r.random() < 0.25 else ""
            self.lines.append(f"{pad}    case {text}{guard}:")
            self.way(inner, depth + 2, loop, returns, nest - 1, after, ty)
            if always and not guard:
                is_last = True
                break
        if after and not is_last:
            self.lines.append(f"{pad}    case _:")
            self.way(dict(scope), depth + 2, loop, returns, nest - 1, after, ty)
        if after:
            scope[after] = ty

    def can_match(self, ty: str) -> bool:
        return ty in KINDS or ty in TYPES or ty in LISTS or ty == "str" or ty.removesuffix(" | None") in FIELDS

    def way(
        self, scope: dict, depth: int, loop: bool, returns: str | None, nest: int, after: str | None, ty: str
    ) -> None:
        start = len(self.lines)
        self.block(scope, depth, loop, returns, nest)
        found = [n for n in scope if n not in self.foreign][-3:]
        if self.r.random() < 0.5:
            self.lines.append(
                f"{'    ' * depth}print({', '.join(self.shown(n, scope[n], scope) for n in found if '|' not in scope[n])})"
            )
        if after:
            self.lines.append(
                f"{'    ' * depth}{after} = {self.expr(ty, scope, 1) if ty != 'list[int]' else '[' + self.expr('int', scope, 1) + ']'}"
            )
        # Code after a `break` or a `return` is never reached.
        leaves = re.compile(rf"^{'    ' * depth}(break|continue|return\b.*|raise\b.*)$")
        for at in range(start, len(self.lines)):
            if leaves.match(self.lines[at]):
                del self.lines[at + 1 :]
                break

    def pattern(self, ty: str, found: dict[str, str], depth: int, names: bool = True) -> tuple[str, bool]:
        """A pattern for this type, and whether it always matches. `found` gets what it sets."""
        r = self.r
        if ty.endswith(" | None"):
            if r.random() < 0.3:
                return "None", False
            if r.random() < 0.7:
                return self.shape(ty.removesuffix(" | None"), found, depth, names)[0], False
            return "_", True
        if depth <= 0 or r.random() < 0.3:
            if names and r.random() < 0.7:
                name = self.new_name()
                found[name] = ty
                return name, True
            return "_", True
        if names and r.random() < 0.15:
            text, always = self.pattern(ty, found, depth, names)
            name = self.new_name()
            if text.isidentifier() and text not in ("True", "False", "None") or " as " in text:
                return text, always
            found[name] = ty
            return f"{text} as {name}", always
        if r.random() < 0.15:
            ways = [self.pattern(ty, {}, depth, False) for _ in range(r.randint(2, 3))]
            if all(not always for _, always in ways):
                return f"({' | '.join(text for text, _ in ways)})", False
        return self.shape(ty, found, depth, names)

    def shape(self, ty: str, found: dict[str, str], depth: int, names: bool) -> tuple[str, bool]:
        r, one = self.r, lambda t: self.pattern(t, found, depth - 1, names)[0]
        if ty == "int":
            return r.choice(["0", "1", "2", "3", "-1", "7", "100", "9223372036854775808", "1 | 2 | 3", "int()"]), False
        if ty == "float":
            return r.choice(["0.5", "-1.0", "0.0", "2.5", "1", "float()"]), False
        if ty == "bool":
            return r.choice(["True", "False"]), False
        if ty == "str":
            return r.choice(["''", "'a'", "'bc'", "'a' | 'b'", "str()", "'100'"]), False
        if ty in FIELDS:
            places, fields = FIELDS[ty]
            by_place = places[: r.randint(0, min(3, len(places)))]
            by_name = r.sample(
                [f for f in fields if f not in by_place], r.randint(0, 2 if len(fields) - len(by_place) > 1 else 0)
            )
            args = [one(fields[f]) for f in by_place] + [f"{f}={one(fields[f])}" for f in by_name]
            return f"{ty}({', '.join(args)})", False
        if ty[0] == "B":
            item = INSIDE[ty]
            parts = r.choice(["", "value={}", "next=None", "value={}, next=Box(value={})"]).split("{}")
            return f"Box({parts[0] + ''.join(one(item) + part for part in parts[1:])})", False
        if ty in PARTS:
            return f"({', '.join(one(t) for t in PARTS[ty])})", False
        if ty == "O1":
            keys = r.sample(["a", "b", "c", "x"], r.randint(0, 2))
            return f"{{{', '.join(f'{key!r}: {one("int")}' for key in keys)}}}", False
        item = INSIDE.get(ty) or ty[5:-1]
        before, after = r.randint(0, 2), r.choice([0, 0, 0, 1, 2])
        parts = [one(item) for _ in range(before)]
        if r.random() < 0.6:
            rest = "_"
            if names and item != "str" and r.random() < 0.6:
                rest = self.new_name()
                found[rest] = f"list[{item}]"
            parts += [f"*{rest}"] + [one(item) for _ in range(after)]
        return (
            f"({', '.join(parts)}{',' if len(parts) == 1 else ''})" if r.random() < 0.3 else f"[{', '.join(parts)}]"
        ), False

    def expr(self, ty: str, scope: dict[str, str], depth: int) -> str:
        r = self.r
        if depth > 0 and r.random() < 0.15:
            e = lambda t: self.expr(t, scope, depth - 1)
            ways = [
                lambda n=n, a=a: self.call_with_options(n, a, scope, depth - 1) for n, a, of in self.options if of == ty
            ]
            for name, of in scope.items():
                if INSIDE.get(of) == ty and of[0] == "T":
                    ways.append(lambda n=name: f"({n}[{e('int')} % len({n})] if {n} else {e(ty)})")
                    ways.append(lambda n=name, o=of: f"pick({n}, {e(ty)})")
                for at, part in enumerate(PARTS.get(of, [])):
                    if part == ty:
                        ways.append(lambda n=name, a=at: f"{n}[{a}]")
                        ways.append(lambda n=name, a=at: f"swap({n})[{1 - a}]")
            if ty == "int":
                ways += [
                    lambda: f"len({e(r.choice(ROWS))})",
                    lambda: f"sum({e('T1')})",
                    lambda: f"{e('T1')}.count({e('int')})",
                ]
                ways += [
                    lambda: f"{e('O1')}.get({e('str')}, {e('int')})",
                    lambda: f"total({e('int')}, *{e('T1')}, **{e('O1')})",
                ]
                ways += [lambda: f"max({e('T1')}, default={e('int')})"]
            if ty == "bool":
                row, item = r.choice([("T1", "int"), ("T2", "D"), ("T3", "str")])
                ways += [lambda: f"({e(item)} in {e(row)})", lambda: f"({e(row)} {r.choice(['==', '!='])} {e(row)})"]
                ways += [
                    lambda: f"({e('T1')} {r.choice(['<', '<=', '>', '>='])} {e('T1')})",
                    lambda: f"({e('str')} in {e('O1')})",
                ]
                ways += [
                    lambda: f"bool({e(r.choice([*ROWS, 'O1']))})",
                    lambda: f"({e('P1')} == {e('P1')})",
                    lambda: f"({e('O1')} == {e('O1')})",
                ]
            if ty == "list[int]":
                ways += [
                    lambda: f"list({e('T1')})",
                    lambda: f"every({self.callable('F1', scope, 1)}, {e(ty)})",
                    lambda: f"[*{e('T1')}, {e('int')}]",
                ]
                ways += [lambda: f"sorted({e('T1')})", lambda: f"list({e('O1')}.values())"]
            if ty == "list[D]":
                ways += [lambda: f"[*{e('T2')}]"]
            if ty == "str":
                ways += [
                    lambda: f"' '.join({e('T3')})[:30]",
                    lambda: f"str({e(r.choice([k for k in SURE if k[0] != 'B']))})[:40]",
                    lambda: f"' '.join({e('O1')})",
                ]
            if call := self.generic_call(ty, scope, depth - 1):
                ways += [lambda: call] * 2
            if ways:
                return r.choice(ways)()
        return super().expr(ty, scope, depth)

    def new(self, ty: str, scope: dict[str, str], depth: int, e) -> str:
        r = self.r
        if ty == "T":
            return self.thing
        if ty == "list[T]":
            return r.choice(
                [f"[{self.thing}]", f"[{self.thing}, {self.thing}]", f"([{self.thing}] * 3)", f"[{self.thing}][:0]"]
            )
        if ty not in KINDS:
            return super().new(ty, scope, depth, e)
        if ty in PARTS:
            return f"({', '.join(e(t) if depth > 0 else self.expr(t, scope, 0) for t in PARTS[ty])})"
        if ty == "O1":
            if depth <= 0:
                return r.choice(["({'a': 1})", "({'b': 2, 'a': 3})", "named(x=5)"])
            ways = [
                lambda: f"named(a={e('int')}, c={e('int')})", lambda: f"({{'a': {e('int')}, {e('str')}: {e('int')}}})"
            ]
            ways += [
                lambda: f"({{**{e('O1')}, 'b': {e('int')}}})",
                lambda: f"({e('O1')} | {e('O1')})",
                lambda: f"named(**{e('O1')})",
            ]
            return r.choice(ways)()
        item = INSIDE[ty]
        value = lambda: e(item) if depth > 0 else self.expr(item, scope, 0)
        if ty[0] == "B":
            return f"Box({', '.join(value() for _ in range(r.choice([1, 1, 2, 3])))})"
        ways = [lambda: f"rows({', '.join(value() for _ in range(r.choice([1, 2, 2, 3])))})"]
        if depth > 0:
            ways += [lambda: f"({e(ty)} + {e(ty)})", lambda: f"{e(ty)}[{r.choice(['1:', ':2', '::-1', ':-1'])}]"]
            if ty != "T3":
                c = self.new_name("c")
                ways += [lambda: f"tuple({e(f'list[{item}]')})", lambda: f"({e(ty)} * {r.choice('0123')})"]
                ways += [lambda: f"tuple({self.expr(item, scope | {c: 'int'}, 1)} for {c} in range({r.randint(0, 4)}))"]
        return r.choice(ways)()

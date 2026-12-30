"""A writer of random typed programs with values that can have one of several types."""

import re

from writers_shapes import SHAPES, ShapeWriter

# The types of each union. `R` is a class with its own `__eq__`, `__bool__` and `__len__`.
PARTS = {
    "U1": ["int", "str"],
    "U2": ["int", "float"],
    "U3": ["list[int]", "int", "None"],
    "U4": ["D", "V"],
    "U5": ["str", "bool", "float", "None"],
    "U6": ["P1", "str"],
    "U7": ["int", "str", "float", "bool", "list[int]", "D", "V", "T1", "O1", "None"],
    "U8": ["R", "int", "D"],
    "U9": ["T1", "O1"],
}
HOLDERS = {
    "X1": "list[U1]",
    "X2": "list[U2]",
    "X3": "dict[str, U1]",
    "X4": "dict[U1, int]",
    "X5": "set[U1]",
    "X6": "tuple[U1, int]",
    "X7": "list[U7]",
    "X8": "list[U4]",
    "X9": "dict[U2, str]",
    "Y1": "list[X6]",
    "Y2": "list[X1]",
    "Y3": "Box[U1]",
    "Y4": "list[U5]",
    "Y5": "list[U8]",
    "Y6": "tuple[U2, ...]",
    "Y7": "dict[X6, U2]",
}
ITEMS = {"X1": "U1", "X2": "U2", "X7": "U7", "X8": "U4", "Y1": "X6", "Y2": "X1", "Y4": "U5", "Y5": "U8", "Y6": "U2"}
ENTRIES = {"X3": ("str", "U1"), "X4": ("U1", "int"), "X9": ("U2", "str"), "Y7": ("X6", "U2")}
CHECKS = {
    "int": "isinstance({}, int)",
    "float": "isinstance({}, float)",
    "bool": "isinstance({}, bool)",
    "str": "isinstance({}, str)",
    "list[int]": "isinstance({}, list)",
    "D": "isinstance({}, D)",
    "V": "isinstance({}, V)",
    "R": "isinstance({}, R)",
    "T1": "isinstance({}, tuple)",
    "P1": "isinstance({}, tuple)",
    "O1": "isinstance({}, dict)",
    "None": "{} is None",
}
UNIONS = '''\
class R:
    def __init__(self, n: int) -> None:
        self.n = n

    def __eq__(self, other: object) -> bool:
        return isinstance(other, R) and self.n % 5 == other.n % 5

    def __hash__(self) -> int:
        return self.n % 5

    def __bool__(self) -> bool:
        return self.n % 3 != 0

    def __len__(self) -> int:
        return self.n % 7

    def __repr__(self) -> str:
        return f"R<{self.n}>"


class Slot:
    kind: int | str = "slot"

    def __init__(self, value: int | str, *others: int | str) -> None:
        self.value = value
        self.others: list[int | str] = [*others]
        self.maybe: int | str | None = None
        self.number: int | float = 0

    def put(self, value: int | str) -> int | str:
        old, self.value = self.value, value
        if isinstance(old, int):
            self.others.append(old ^ 1)
        else:
            self.others.append(old[:9] + "!")
        self.maybe = old if self.maybe is None else None
        return old

    def size(self) -> int:
        match self.value:
            case int(n):
                return abs(n) % 100
            case str(s):
                return len(s)

    def text(self) -> str:
        if isinstance(self.value, str):
            self.value += "+"
            return self.value[-20:]
        self.value ^= 5
        self.number += 0.5
        return str(self.value)


class Odd(Exception):
    def __init__(self, what: int | str | list[int]) -> None:
        self.what = what


'''


class UnionWriter(ShapeWriter):
    attributes = ShapeWriter.attributes | {
        "Slot": {"value": "U1", "number": "U2", "others": "X1", "maybe": "U1 | None"},
        "R": {"n": "int"},
        "Y3": {"value": "U1", "others": "X1"},
    }
    methods = ShapeWriter.methods | {
        "Slot": {"put": (["U1"], "U1"), "size": ([], "int"), "text": ([], "str")},
        "Y3": {"put": (["U1"], "U1"), "get": (["int"], "U1"), "joined": (["Y3"], "Y3"), "size": ([], "int")},
    }

    def program(self) -> str:
        before, _, rest = super().program().partition(SHAPES)
        # These functions return a value that has the type of the union in any context.
        says = [
            f"def as_{name.lower()}(x: {self.written(name)}) -> {self.written(name)}:\n    return x\n" for name in [
                *PARTS, *HOLDERS
            ]
        ]
        return before + SHAPES + UNIONS + "\n\n".join(says) + "\n\n" + rest

    def type(self) -> str:
        r = self.r
        if r.random() < 0.5:
            return super().type()
        return r.choice([*PARTS, *PARTS, *HOLDERS, "Slot", "R", "U1 | None", "U4 | None"])

    def written(self, ty: str) -> str:
        def one(found: re.Match[str]) -> str:
            name = found[0]
            return self.written(HOLDERS[name]) if name in HOLDERS else " | ".join(self.written(p) for p in PARTS[name])

        return super().written(re.sub(r"\b[UXY]\d\b", one, ty))

    def is_new_kind(self, ty: str) -> bool:
        return ty in PARTS or ty in HOLDERS or ty in ("Slot", "R")

    def shown(self, value: str, ty: str, scope: dict[str, str] | None = None) -> str:
        if ty == "X5":
            return f"sorted({value}, key=repr)"
        if ty in ("Slot", "Y3"):
            return f"{value}.value"
        return value if self.is_new_kind(ty) or ty == "None" else super().shown(value, ty, scope)

    def set(self, name: str, ty: str, scope: dict[str, str], pad: str, depth: int) -> None:
        if not self.is_new_kind(ty):
            return super().set(name, ty, scope, pad, depth)
        is_new = self.declared.setdefault(name, ty) == ty and name not in scope and name not in self.foreign
        value = self.expr(ty, scope, depth)
        if ty in PARTS and self.r.random() < 0.3:
            a, b = (self.expr(self.r.choice(PARTS[ty]), scope, 1) for _ in range(2))
            value = f"{a} if {self.condition(scope, 1)} else {b}"
        if ty in PARTS and self.r.random() < 0.92:
            # Otherwise it is known which of the types the value has, and most tests make no sense.
            value = f"as_{ty.lower()}({value})"
        self.lines.append(f"{pad}{name}: {self.written(ty)} = {value}" if is_new else f"{pad}{name} = {value}")
        scope[name] = ty

    def function(self, name: str, scope: dict[str, str]) -> None:
        r = self.r
        if r.random() < 0.15:
            name, params, item = name.replace("f", "y"), [self.type() for _ in range(r.randint(0, 2))], r.choice(
                ["U1", "U2", "U5", "X6"]
            )
            self.define(name, params, f"Iterator[{item}]", scope, "", yields=item)
            self.generators.append((name, params, item))
        else:
            super().function(name, scope)

    def statement(self, scope: dict[str, str], depth: int, loop: bool, returns: str | None, nest: int) -> None:
        r, pad = self.r, "    " * depth
        kind = r.random()
        if kind < 0.22 and nest:
            return self.narrow(scope, depth, loop, returns, nest)
        if kind < 0.3 and nest:
            return self.each(scope, depth, loop, returns, nest)
        if kind < 0.42:
            return self.change_holder(scope, pad)
        if kind < 0.46:
            return self.print_unions(scope, pad)
        if kind < 0.49 and nest:
            return self.raise_odd(scope, depth, loop, returns, nest)
        super().statement(scope, depth, loop, returns, nest)

    def print_unions(self, scope: dict[str, str], pad: str) -> None:
        r = self.r
        types = [r.choice([*PARTS, *HOLDERS]) for _ in range(r.randint(1, 3))]
        values = [self.shown(self.sure(ty, scope, 1), ty, scope) for ty in types]
        if r.random() < 0.4:
            wraps = [
                r.choice(["{{({})}}", "{{({})!r:>22}}", "{{({})!s:<9}}"]).format(value)
                for value in values
                if '"' not in value
            ]
            return self.lines.append(f'{pad}print(f"{"|".join(wraps)}")')
        self.lines.append(f"{pad}print({', '.join(values)})")

    def subject(self, ty: str, scope: dict[str, str], pad: str) -> str:
        """A variable with the type of a union, or an attribute, that tests can narrow."""
        r = self.r
        names = [n for n, t in scope.items() if t == ty and self.declared.get(n) == ty]
        if ty == "U1":
            names += [f"{n}.value" for n, t in scope.items() if t == "Slot"]
        if names and r.random() < 0.6:
            return r.choice(names)
        name = self.new_name()
        self.set(name, ty, scope, pad, 2)
        return name

    def narrow(self, scope: dict[str, str], depth: int, loop: bool, returns: str | None, nest: int) -> None:
        """Branches for some or all types that a value can have."""
        r, pad = self.r, "    " * depth
        ty = r.choice([*PARTS])
        name = self.subject(ty, scope, pad)
        parts = r.sample(PARTS[ty], len(PARTS[ty]))
        if "bool" in parts and "int" in parts:
            # In Python, a `bool` is also an `int`.
            parts.remove("bool")
            parts.insert(r.randint(0, parts.index("int")), "bool")
        is_match, count = r.random() < 0.5, r.randint(1, len(parts))
        after, of = (self.new_name(), r.choice(["int", "str", "U1", "U2"])) if r.random() < 0.3 else (None, "int")
        if after:
            self.declared[after] = of
            if of in PARTS:
                self.lines.append(f"{pad}{after}: {self.written(of)}")
        if is_match:
            self.lines.append(f"{pad}match {name}:")
        rest = [*parts]
        for number, part in enumerate(parts[:count]):
            found = {name: part} if name in scope else {}
            is_last = count == len(parts) and number == count - 1
            if is_match:
                if r.random() < 0.3:
                    small: dict[str, str] = {}
                    text = self.some_of(part, small)
                    self.lines.append(f"{pad}    case {text}:")
                    self.declared |= small
                    self.way(scope | small, depth + 2, loop, returns, nest - 1, after, of)
                text, more = self.all_of(part)
                self.declared |= more
                self.lines.append(f"{pad}    case {text}:")
                self.way(scope | found | more, depth + 2, loop, returns, nest - 1, after, of)
            else:
                test = CHECKS[part].format(name)
                if len(rest) > 2 and r.random() < 0.2 and not {part, rest[1]} & {"None", "bool"} and "bool" not in rest:
                    both = [re.search(r", (\w+)\)", CHECKS[p])[1] for p in (part, rest[1])]
                    test, found = f"isinstance({name}, ({', '.join(both)}))", {}
                    inner = {n: t for n, t in scope.items() if n != name}
                else:
                    inner = scope
                word = "if" if number == 0 else "elif"
                self.lines.append(f"{pad}else:" if is_last and number and r.random() < 0.6 else f"{pad}{word} {test}:")
                self.way(inner | found, depth + 1, loop, returns, nest - 1, after, of)
            rest.remove(part)
        if after and (not is_match or rest):
            self.lines.append(f"{pad}    case _:" if is_match else f"{pad}else:" if self.lines[-1] and rest else "")
            if not is_match and not rest:
                self.lines.pop()
                self.lines.append(f"{pad}{after} = {self.expr(of, scope, 1)}")
            else:
                self.way(dict(scope), depth + 1 + is_match, loop, returns, nest - 1, after, of)
        if after:
            scope[after] = of

    def way(self, scope, depth, loop, returns, nest, after, ty) -> None:
        super().way(scope, depth, loop, returns, nest, after, ty)

    def all_of(self, part: str) -> tuple[str, dict[str, str]]:
        """A pattern for every value of a type, and what it sets."""
        r, name = self.r, self.new_name()
        base = {"list[int]": "list", "T1": "tuple", "P1": "tuple", "O1": "dict"}.get(part, part)
        if part == "None":
            return "None", {}
        if part == "P1" and r.random() < 0.5:
            other = self.new_name()
            return f"({name}, {other})", {name: "int", other: "str"}
        if part in ("int", "str", "float", "bool") and r.random() < 0.4:
            return f"{base}({name})", {name: part}
        if r.random() < 0.3:
            return f"{base}() as {name}", {name: part}
        return f"{base}()", {}

    def some_of(self, part: str, found: dict[str, str]) -> str:
        """A pattern for some values of a type."""
        r = self.r
        if part == "None":
            return "None"
        if part == "R":
            return "R(n=3)"
        if part in ("int", "bool", "float", "str"):
            return self.shape(part, found, 1, True)[0]
        return self.shape(part, found, 2, True)[0]

    def each(self, scope: dict[str, str], depth: int, loop: bool, returns: str | None, nest: int) -> None:
        r, pad = self.r, "    " * depth
        names = [n for n, t in scope.items() if t in ITEMS or t in ENTRIES]
        ty = scope[name] if (name := r.choice([*names, ""])) else r.choice([*ITEMS, *ENTRIES])
        source, one, two = name or self.sure(ty, scope, 1), self.new_name("i"), self.new_name("i")
        if ty in ENTRIES:
            key, value = ENTRIES[ty]
            line, inner = r.choice([
                (f"for {one}, {two} in {source}.items():", {one: key, two: value}),
                (f"for {one} in {source}:", {one: key}),
                (f"for {one} in {source}.values():", {one: value}),
            ])
        elif ITEMS[ty] == "X6" and r.random() < 0.5:
            line, inner = f"for {one}, {two} in {source}:", {one: "U1", two: "int"}
        else:
            line, inner = r.choice([
                (f"for {one} in {source}:", {one: ITEMS[ty]}),
                (f"for {one}, {two} in enumerate({source}):", {one: "int", two: ITEMS[ty]}),
                (f"for {one}, {two} in zip({source}, {source}):", {one: ITEMS[ty], two: ITEMS[ty]}),
                (f"for {one} in reversed({source}):", {one: ITEMS[ty]}),
            ])
        self.declared |= inner
        self.lines.append(pad + line)
        there = {n: t for n, t in scope.items() if n != name} | inner
        if r.random() < 0.5:
            self.lines.append(f"{pad}    print({', '.join(self.shown(n, t, there) for n, t in inner.items())})")
        self.block(there, depth + 1, True, returns, nest - 1)

    def raise_odd(self, scope: dict[str, str], depth: int, loop: bool, returns: str | None, nest: int) -> None:
        r, pad = self.r, "    " * depth
        name, what = self.new_name("e"), self.new_name()
        self.lines.append(f"{pad}try:")
        self.block(dict(scope), depth + 1, loop, returns, 0)
        self.lines.append(f"{pad}    raise Odd({self.expr(r.choice(['int', 'str', 'list[int]']), scope, 2)})")
        self.lines.append(f"{pad}except Odd as {name}:")
        self.lines.append(f"{pad}    {what} = {name}.what")
        self.lines.append(
            f"{pad}    print({what}, {what} == {self.expr(r.choice(['int', 'str', 'list[int]']), scope, 1)})"
        )
        if r.random() < 0.5:
            self.lines.append(f"{pad}    if isinstance({what}, {r.choice(['int', 'str', 'list', '(int, str)'])}):")
            self.block(dict(scope), depth + 2, loop, returns, 0)

    def change_holder(self, scope: dict[str, str], pad: str) -> None:
        r = self.r
        names = [
            n for n in self.mine(scope, len(pad) // 4, None) if scope[n] in HOLDERS or scope[n] in ("Slot", "U2", "U1")
        ]
        if not names or r.random() < 0.2:
            return self.set(self.new_name(), r.choice([*HOLDERS, "Slot", "U2"]), scope, pad, 2)
        name = r.choice(names)
        ty, e = scope[name], lambda t: self.expr(t, scope, 1)
        if ty == "U2":
            lines = [f"{name} {op}= {e(r.choice(['int', 'float', 'U2']))}" for op in "+-*"] + [
                f"{name} //= 3", f"{name} %= 7", f"{name} /= 2"
            ]
        elif ty == "U1":
            lines = [
                f"if isinstance({name}, int):\n{pad}    {name} += {e('int')}",
                f"if not isinstance({name}, int):\n{pad}    {name} += {e('str')}",
            ]
            lines += [f"if isinstance({name}, str):\n{pad}    {name} = {e('int')}\n{pad}    {name} -= 1"]
        elif ty == "Slot":
            part, of = r.choice([("value", "U1"), ("maybe", "U1"), ("number", "U2"), ("others", "X1")])
            lines = [
                f"{name}.{part} = {e(of)}",
                f"{name}.number += {e(r.choice(['int', 'float']))}",
                f"{name}.others.append({e('U1')})",
            ]
            lines += [
                f"if isinstance({name}.value, int):\n{pad}    {name}.value += {e('int')}",
                f"{name}.others[:1] = {e('X1')}",
            ]
            lines += [f"if {name}.maybe is not None:\n{pad}    print({name}.maybe)"]
        elif ty in ENTRIES:
            key, value = ENTRIES[ty]
            lines = [
                f"{name}[{e(key)}] = {e(value)}",
                f"{name}.pop({e(key)}, {e(value)})",
                f"{name}.setdefault({e(key)}, {e(value)})",
            ]
            lines += [f"{name}.update({e(ty)})", f"{name} |= {e(ty)}", f"print({name}.get({e(key)}))"]
            lines += [f"if {name}:\n{pad}    del {name}[next(iter({name}))]"]
        elif ty == "X5":
            lines = [
                f"{name}.add({e('U1')})",
                f"{name}.discard({e('U1')})",
                f"{name}.update({e('X1')})",
                f"{name} {r.choice('|&-^')}= {e('X5')}",
            ]
        elif ty == "X6":
            one, two = self.new_name(), self.new_name()
            self.declared |= {one: "U1", two: "int"}
            self.lines.append(f"{pad}{one}, {two} = {name}")
            scope |= {one: "U1", two: "int"}
            return
        elif ty == "Y3":
            lines = [
                f"{name}.value = {e('U1')}",
                f"{name}.others.append({e('U1')})",
                f"{name}.next = {e('Y3')}",
                f"print({name}.put({e('U1')}))",
            ]
        elif ty == "Y6":
            lines = [f"{name} += ({e('U2')},)", f"{name} = {name}[1:]", f"print({name}.count({e('U2')}))"]
        else:
            item = ITEMS[ty]
            x = e(item)
            lines = [
                f"{name}.append({x})",
                f"{name}.insert({e('int')}, {x})",
                f"{name}.extend({e(ty)})",
                f"{name} += {e(ty)}",
                f"{name}.reverse()",
            ]
            lines += [f"if {x} in {name}:\n{pad}    {name}.remove({x})\n{pad}    print({name})"]
            lines += [f"if {name}:\n{pad}    {name}[{r.choice(['0', '-1'])}] = {x}\n{pad}    print({name}.pop())"]
            lines += [
                f"{name}[{r.choice(['1:', ':1', '::2', '1:2'])}] = {name}[{r.choice(['1:', ':1', '::2', '1:2'])}]",
                f"del {name}[1:]",
            ]
            if item != "U4":
                lines += [f"{name}.sort(key={r.choice(['str', 'repr', f'lambda a: (str(a), 1)'])})"]
            lines += [f"print({name}.count({x}), {x} in {name})", f"print({name} == {e(ty)}, {name} * 2)"]
            if ty == "X2":
                lines += [f"{name}.sort()", f"print(max({name}, default=0), min({name}, default=0.5))"] * 2
        self.lines.append(pad + r.choice(lines))

    def sure(self, ty: str, scope: dict[str, str], depth: int) -> str:
        """A value that has this type in any context."""
        if ty not in PARTS and ty not in HOLDERS:
            return self.expr(ty, scope, depth)
        names = [n for n, t in scope.items() if t == ty]
        if names and self.r.random() < 0.6:
            return self.r.choice(names)
        return f"as_{ty.lower()}({self.expr(ty, scope, depth)})"

    def expr(self, ty: str, scope: dict[str, str], depth: int) -> str:
        r = self.r
        if ty in PARTS and r.random() < 0.6:
            part = r.choice(PARTS[ty])
            return "None" if part == "None" else self.expr(part, scope, depth - 1)
        if depth <= 0 or r.random() > 0.2:
            return super().expr(ty, scope, depth)
        e = lambda t: self.expr(t, scope, depth - 1)
        s = lambda t: self.sure(t, scope, depth - 1)
        quiet = lambda t: self.without_sets(lambda: s(t))
        any_union, any_list = r.choice([*PARTS]), r.choice([*ITEMS])
        c = self.new_name("c")
        names = [n for n, t in scope.items() if t in PARTS and ty in PARTS[t]]
        ways = []
        if names and ty in CHECKS and not (ty == "int" and "bool" in PARTS[scope[names[0]]]):
            ways += [lambda: f"({names[0]} if {CHECKS[ty].format(names[0])} else {e(ty)})"] * 2
        if ty == "int":
            ways += [
                lambda: f"len({s(r.choice([*HOLDERS][:2] + ['X3', 'X4', 'X5', 'X7', 'Y1']))})",
                lambda: f"{s('X1')}.count({e('U1')})",
                lambda: f"{s('X7')}.count({e('U7')})",
                lambda: f"[*{s('X1')}, 7].index({r.choice(['7', "as_u1(7)", e('U1')])})",
                lambda: f"{s('X4')}.get({e('U1')}, {e('int')})",
                lambda: f"sum(1 for {c} in {quiet('X1')} if isinstance({c}, {r.choice(['int', 'str'])}))",
                lambda: f"sum({c} if isinstance({c}, int) else len({c}) for {c} in {quiet('X1')})",
                lambda: f"int({s('U2')})",
                lambda: f"round({s('U2')})",
                lambda: f"{s('X6')}[1]",
                lambda: f"len({s(r.choice(['U6', 'U9']))})",
                lambda: f"Slot({e('U1')}, {e('U1')}).size()",
                lambda: f"R({e('int')}).n",
            ]
        elif ty == "float":
            ways += [
                lambda: f"float({s('U2')})",
                lambda: f"({s('U2')} * {e('float')})",
                lambda: f"({s('U2')} / 4)",
                lambda: f"({e('float')} - {s('U2')})",
            ]
        elif ty == "bool":
            one = any_union
            names_of = ["int", "str", "float", "bool", "list", "D", "V", "tuple", "dict", "R"]
            ways += [
                lambda: f"({s(one)} {r.choice(['==', '!='])} {e(one)})",
                lambda: f"({s(one)} {r.choice(['==', '!='])} {s(one)})",
                lambda: f"({e(r.choice([p for p in PARTS[one] if p != 'None']))} {r.choice(['==', '!='])} {s(one)})",
                lambda: f"({s('U1')} {r.choice(['==', '!='])} {s(r.choice(['U2', 'U3', 'U5', 'U7']))})",
                lambda: f"({e(ITEMS[any_list])} {r.choice(['in', 'not in'])} {s(any_list)})",
                lambda: f"({s(any_list)} {r.choice(['==', '!='])} {s(any_list)})",
                lambda: f"({s('U1')} {r.choice(['in', 'not in'])} {s(r.choice(['X4', 'X5', 'X1']))})",
                lambda: f"({s('X5')} {r.choice(['==', '<=', '>', '!='])} {s('X5')})",
                lambda: f"({s('X6')} {r.choice(['==', '!='])} {s('X6')})",
                lambda: f"({s(r.choice([*ENTRIES]))} == {s(r.choice([*ENTRIES][:1]))})",
                lambda: f"bool({s(one)})",
                lambda: f"(not {s(one)})",
                lambda: f"isinstance({s(one)}, {r.choice(names_of)})",
                lambda: f"isinstance({s(one)}, ({', '.join(r.sample(names_of, 2))}))",
                lambda: f"({s('U2')} {r.choice(['<', '<=', '>', '>='])} {e(r.choice(['U2', 'int', 'float']))})",
                lambda: f"({e('int')} {r.choice(['<', '<=', '>', '>='])} {s('U2')})",
                lambda: f"({s(r.choice(['U3', 'U5', 'U7']))} {r.choice(['is', 'is not'])} None)",
                lambda: f"{r.choice(['any', 'all'])}({c} == {e('U1')} for {c} in {quiet('X1')})",
                lambda: f"{r.choice(['any', 'all'])}({s(any_list)})",
                lambda: f"({s('U1')} in ({e('int')}, {e('str')}))",
                lambda: f"({s('U8')} == R({e('int')}))",
                lambda: f"(hash({s('U1')}) == hash({s('U1')}))",
            ]
        elif ty == "str":
            ways += [
                lambda: f"{r.choice(['str', 'repr'])}({s(r.choice([*PARTS, 'X1', 'X2', 'X3', 'X6', 'X7', 'Y1', 'Y6']))})[:60]",
                lambda: f"' '.join(str({c}) for {c} in {quiet(any_list)})[:60]",
                lambda: f"f\"{{{s(any_union)}}}\"[:60]",
                lambda: f"{s('X9')}.get({e('U2')}, {e('str')})",
                lambda: f"', '.join({c} for {c} in {quiet('X1')} if isinstance({c}, str))[:60]",
                lambda: f"Slot({e('U1')}).text()",
            ]
        elif ty == "list[int]":
            ways += [
                lambda: f"[{c} for {c} in {quiet('X1')} if isinstance({c}, int)]", lambda: f"list({s('X4')}.values())"
            ]
        elif ty == "U1":
            ways += [
                lambda: f"{s('X6')}[0]",
                lambda: f"{s('X3')}.get({e('str')}, {e('U1')})",
                lambda: f"({s('U1')} or {s('U1')})",
                lambda: f"({s('U1')} and {s('U1')})",
                lambda: f"({s('U1')} if {self.condition(scope, 1)} else {s('U1')})",
                lambda: f"next(({c} for {c} in {quiet('X1')} if {c} != {e('U1')}), {e('U1')})",
                lambda: f"{r.choice(['min', 'max'])}({s('X1')}, key=str, default={e('U1')})",
                lambda: "Slot.kind",
            ]
        elif ty == "U2":
            ways += [
                lambda: f"({s('U2')} {r.choice(['+', '-', '*'])} {e(r.choice(['int', 'U2', 'float']))})",
                lambda: f"({e('int')} {r.choice(['+', '-', '*'])} {s('U2')})",
                lambda: f"({s('U2')} {r.choice(['//', '%'])} {r.choice(['3', '-7', '2.5'])})",
                lambda: f"{r.choice(['-', '+'])}{s('U2')}",
                lambda: f"abs({s('U2')})",
                lambda: f"{r.choice(['min', 'max'])}({s('U2')}, {s('U2')})",
                lambda: f"{r.choice(['min', 'max'])}({s('X2')}, default={e('U2')})",
                lambda: f"({s('U2')} or {s('U2')})",
            ]
        if not ways:
            return super().expr(ty, scope, depth)
        return r.choice(ways)()

    def new(self, ty: str, scope: dict[str, str], depth: int, e) -> str:
        r = self.r
        if ty in PARTS:
            part = r.choice(PARTS[ty])
            return "None" if part == "None" else self.expr(part, scope, depth - 1)
        if ty in ("U1 | None", "U4 | None"):
            return "None" if r.random() < 0.3 else self.expr(ty[:2], scope, depth - 1)
        if ty == "R":
            return f"R({self.expr('int', scope, depth - 1)})"
        if ty == "Slot":
            return f"Slot({', '.join(self.expr('U1', scope, depth - 1) for _ in range(r.randint(1, 3)))})"
        if ty not in HOLDERS:
            return super().new(ty, scope, depth, e)
        x = lambda t: self.expr(t, scope, depth - 1)
        s = lambda t: self.sure(t, scope, depth - 1)
        c, more = self.new_name("c"), depth > 0
        quiet = lambda t: self.without_sets(lambda: s(t))
        if ty in ENTRIES:
            key, value = ENTRIES[ty]
            ways = [lambda: f"({{{', '.join(f'{x(key)}: {x(value)}' for _ in range(r.randint(1, 3)))}}})"]
            if more:
                ways += [
                    lambda: f"({s(ty)} | {s(ty)})",
                    lambda: f"{s(ty)}.copy()",
                    lambda: f"({{{c}: {s(value)} for {c} in {quiet(ty)}}})",
                ]
            return r.choice(ways)()
        if ty == "X5":
            ways = [lambda: f"({{{', '.join(x('U1') for _ in range(r.randint(1, 3)))}}})"]
            if more:
                ways += [
                    lambda: f"({s('X5')} {r.choice('|&-^')} {s('X5')})",
                    lambda: f"set({s('X1')})",
                    lambda: f"({{{c} for {c} in {quiet('X1')}}})",
                ]
            return r.choice(ways)()
        if ty == "X6":
            return f"({x('U1')}, {x('int')})"
        if ty == "Y3":
            return f"Box[{self.written('U1')}]({', '.join(x('U1') for _ in range(r.randint(1, 3)))})"
        item = ITEMS[ty]
        if ty == "Y6":
            return f"({x(item)}, {x(item)})" if not more or r.random() < 0.6 else f"tuple({s('X2')})"
        ways = [lambda: f"[{', '.join(x(item) for _ in range(r.randint(1, 4)))}]"] * 2
        if more:
            ways += [
                lambda: f"({s(ty)} + {s(ty)})",
                lambda: f"{s(ty)}[{r.choice(['1:', ':2', '::-1', '::2'])}]",
                lambda: f"({s(ty)} * {r.choice('0123')})",
                lambda: f"[{c} for {c} in {quiet(ty)}{r.choice(['', f' if {c}', f' if not {c}'])}]",
                lambda: f"[*{s(ty)}, {x(item)}]",
                lambda: f"list({s(ty)})",
                lambda: f"{s(ty)}.copy()",
                lambda: f"list(reversed({s(ty)}))",
                lambda: f"[{s(item)} for {c} in range({r.randint(0, 3)})]",
            ]
            if ty == "X1":
                ways += [
                    lambda: f"sorted({s('X1')}, key=str)",
                    lambda: f"list({s('X3')}.values())",
                    lambda: f"sorted({s('X5')}, key=repr)",
                ]
            if ty == "X2":
                ways += [
                    lambda: f"sorted({s('X2')}{r.choice(['', ', reverse=True'])})",
                    lambda: f"list({s('Y6')})",
                    lambda: f"list({s('X9')})",
                ]
        return r.choice(ways)()

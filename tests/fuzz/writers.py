"""Writers of random typed programs for the scripts next to this one."""

import builtins
import random
import re

INTS = ["0", "1", "-1", "2", "3", "-3", "4", "5", "7", "8", "-8", "10", "16", "60", "100", "1000", "-1000"]
EDGES = ["9223372036854775807", "(-9223372036854775808)", "4611686018427387904", "9007199254740993", "3037000500"]
EDGES += ["9223372036854775808", "(-9223372036854775809)", "(-4611686018427387905)", "0x1_0000_0000_0000_0000"]
EDGES += ["340282366920938463463374607431768211455", "(-(10**40))"]
# In an object, these look like the address of a large number.
EDGES += ["(-9223372036854775807)", "(-9223372032559808512)", "(-9223090561878065153)", "(-9223090561878065152)"]
FLOATS = ["0.0", "-0.0", "1.0", "-1.0", "0.5", "-0.5", "2.0", "1.5", "2.5", "0.1", "3.7", "-7.25", "1e16", "1e-5"]
FLOAT_EDGES = [
    "1e308", "5e-324", "9007199254740992.0", "9.223372036854775807e18", "1e300 * 1e300", "(1e300 * 1e300 * 0.0)"
]
TYPES = ["int", "float", "bool"]
ERRORS = [
    "ZeroDivisionError", "ArithmeticError", "ValueError", "OverflowError", "IndexError", "LookupError", "AssertionError"
]


class Writer:
    """Writes only programs that Typhon accepts: with types, and with every variable set."""

    def __init__(self, seed: int):
        self.r = random.Random(seed)
        self.lines: list[str] = []
        self.functions: list[tuple[str, list[str], str]] = []
        self.count = 0
        self.closing = 0
        # How often a number is one of the edge cases. Some programs are full of them.
        self.of_edges = self.r.choice([0.03, 0.03, 0.03, 0.3])

    def program(self) -> str:
        scope = {}
        for i in range(self.r.randint(0, 3)):
            ty = self.r.choice(TYPES)
            scope[f"g{i}"] = ty
            self.lines.append(f"g{i} = {self.constant(ty)}")
        for i in range(self.r.randint(1, 4)):
            self.function(f"f{i}", dict(scope))
        scope = dict(scope)
        for _ in range(self.r.randint(3, 9)):
            self.statement(scope, 0, False, None, 2)
        for name, params, _ in self.functions:
            args = ", ".join(self.expr(t, scope, 1) for t in params)
            self.lines.append(f"print({name}({args}))")
        return "\n".join(self.lines) + "\n"

    def function(self, name: str, scope: dict[str, str]) -> None:
        params = [self.r.choice(TYPES) for _ in range(self.r.randint(0, 4))]
        returns = self.r.choice(TYPES)
        names = [f"p{i}" for i in range(len(params))]
        listed = ", ".join(f"{n}: {t}" for n, t in zip(names, params))
        self.lines.append(f"def {name}({listed}) -> {returns}:")
        scope |= dict(zip(names, params))
        for _ in range(self.r.randint(1, 5)):
            self.statement(scope, 1, False, returns, 2)
        self.lines.append(f"    return {self.expr(returns, scope, 3)}")
        self.functions.append((name, params, returns))

    def mine(self, scope: dict[str, str], depth: int, returns: str | None) -> list[str]:
        """The variables that can be set here. Functions only read those of the module."""
        return [n for n in scope if not (depth and returns and n.startswith("g"))]

    def without_sets(self, write):
        """The result of `write`, without any `:=`, which isn't allowed everywhere."""
        return write()

    def block(self, scope: dict[str, str], depth: int, loop: bool, returns: str | None, nest: int) -> None:
        inner = dict(scope)
        for _ in range(self.r.randint(1, 3)):
            self.statement(inner, depth, loop, returns, nest)

    def statement(self, scope: dict[str, str], depth: int, loop: bool, returns: str | None, nest: int) -> None:
        r, pad = self.r, "    " * depth
        kind = r.choice(
            ["set", "set", "set", "update", "update", "print", "print", "if", "for", "while", "jump", "call", "try"]
        )
        mine = [n for n in self.mine(scope, depth, returns) if scope[n] in TYPES]
        if kind == "update" and (names := [n for n in mine if scope[n] != "bool"]):
            name = r.choice(names)
            ops = ["+", "-", "*", "//", "%"] + (["&", "|", "^", ">>"] if scope[name] == "int" else ["/"])
            op = r.choice(ops)
            other = "int" if scope[name] == "int" or r.random() < 0.3 else "float"
            if op == ">>":
                right = r.choice(["1", "3", "70"])
            elif op in ("/", "//", "%"):
                right = self.divisor(other, scope, 2)
            else:
                right = self.expr(other, scope, 2)
            self.lines.append(f"{pad}{name} {op}= {right}")
        elif kind == "print":
            args = [self.expr(r.choice(TYPES), scope, 3) for _ in range(r.randint(1, 3))]
            if r.random() < 0.3:
                args.insert(0, repr(r.choice(["a", "text:", "é\n", ""])))
            if r.random() < 0.2:
                args.append(f"sep={r.choice([', ', '', '-'])!r}")
            self.lines.append(f"{pad}print({', '.join(args)})")
        elif kind == "if" and nest:
            self.lines.append(f"{pad}if {self.condition(scope, 2)}:")
            self.block(scope, depth + 1, loop, returns, nest - 1)
            if r.random() < 0.3:
                self.lines.append(f"{pad}elif {self.condition(scope, 2)}:")
                self.block(scope, depth + 1, loop, returns, nest - 1)
            if r.random() < 0.5:
                self.lines.append(f"{pad}else:")
                self.block(scope, depth + 1, loop, returns, nest - 1)
        elif kind in ("for", "while") and nest:
            self.count += 1
            name = f"i{self.count}"
            if kind == "for":
                step = r.choice(["", "", ", 1", ", 2", ", 3", ", -1", ", -4", f", {self.expr('int', scope, 0)}"])
                low, high = r.choice(
                    [("0", "4"), ("-3", "3"), ("5", "0"), ("7", "-2"), ("9223372036854775805", "9223372036854775807")]
                )
                self.lines.append(f"{pad}for {name} in range({low}, {high}{step}):")
            else:
                self.lines.append(f"{pad}{name} = 0")
                scope[name] = "int"
                self.lines.append(f"{pad}while {name} < {r.randint(1, 4)}:")
                self.lines.append(f"{pad}    {name} += 1")
            inner = dict(scope)
            if kind == "for":
                inner[name] = "int"
            else:
                inner.pop(name)  # Changing the counter could make the loop endless.
            self.block(inner, depth + 1, True, returns, nest - 1)
            if r.random() < 0.3:
                self.lines.append(f"{pad}else:")
                self.block(scope, depth + 1, loop, returns, nest - 1)
        elif kind == "try" and nest:
            self.attempt(scope, depth, loop, returns, nest - 1)
        elif kind == "jump" and (loop or returns) and not self.closing:
            self.lines.append(f"{pad}if {self.condition(scope, 1)}:")
            jumps = (["break", "continue"] if loop else []) + (
                [f"return {self.expr(returns, scope, 1)}"] if returns else []
            )
            self.lines.append(f"{pad}    {r.choice(jumps)}")
        elif kind == "call" and r.random() < 0.3:
            test = self.condition(scope, 1) + (" or True" if r.random() < 0.8 else "")
            self.lines.append(f"{pad}assert {test}, {r.choice(['no', 'é!'])!r}")
        else:
            if mine and r.random() < 0.5:
                name = r.choice(mine)
                ty = scope[name]
            else:
                self.count += 1
                name, ty = f"v{self.count}", r.choice(TYPES)
            self.lines.append(f"{pad}{name} = {self.expr(ty, scope, 3)}")
            scope[name] = ty

    def attempt(self, scope: dict[str, str], depth: int, loop: bool, returns: str | None, nest: int) -> None:
        r, pad = self.r, "    " * depth
        self.lines.append(f"{pad}try:")
        self.block(scope, depth + 1, loop, returns, nest)
        if r.random() < 0.4:
            error = r.choice(["ValueError('no')", "ValueError", f"IndexError({self.expr('int', scope, 1)})"])
            self.lines.append(f"{pad}    if {self.condition(scope, 1)}:")
            self.lines.append(f"{pad}        raise {error}")
        handlers = r.choice([0, 1, 1, 2])
        # A handler that is never reached is an error.
        open_errors = list(ERRORS)
        for _ in range(handlers):
            self.count += 1
            chosen = r.sample(open_errors, r.choice([1, 1, 2]))
            kinds = tuple(getattr(builtins, error) for error in chosen)
            open_errors = [error for error in open_errors if not issubclass(getattr(builtins, error), kinds)]
            name, classes = f"e{self.count}", ", ".join(chosen)
            self.lines.append(f"{pad}except {f'({classes})' if ',' in classes else classes} as {name}:")
            self.lines.append(f"{pad}    print({name}, repr({name}))")
            self.block(scope, depth + 1, loop, returns, nest)
            if r.random() < 0.2:
                self.lines.append(f"{pad}    raise")
        if not handlers or r.random() < 0.3:
            self.lines.append(f"{pad}finally:")
            # This block must not end with a `return` or a `break`.
            self.closing += 1
            self.block(scope, depth + 1, loop, returns, nest)
            self.closing -= 1

    def constant(self, ty: str) -> str:
        r = self.r
        if ty == "bool":
            return r.choice(["True", "False"])
        if ty == "int" and r.random() < 0.01:
            # Long runs of ones and zeros find mistakes with carries.
            value = 0
            for _ in range(r.randint(1, 5)):
                value = value << r.randint(1, 90) | r.choice([0, (1 << r.randint(1, 64)) - 1, r.getrandbits(64)])
            return f"({r.choice('+-')}{value})"
        usual, edges = (INTS, EDGES) if ty == "int" else (FLOATS, FLOAT_EDGES)
        return r.choice(edges if r.random() < self.of_edges else usual)

    def condition(self, scope: dict[str, str], depth: int) -> str:
        """A condition of any type, also inside `and`, `or` and `not`."""
        r = self.r
        if depth and r.random() < 0.4:
            left, right = self.condition(scope, depth - 1), self.condition(scope, depth - 1)
            return r.choice([f"({left} and {right})", f"({left} or {right})", f"(not {left})"])
        return self.expr(r.choice(["bool", "bool", "int", "float"]), scope, depth)

    def divisor(self, ty: str, scope: dict[str, str], depth: int) -> str:
        """A value that usually isn't zero, so that programs get further."""
        value = self.expr(ty, scope, depth)
        other = {"int": "3", "float": "0.5", "bool": "True"}[ty]
        return value if self.r.random() < 0.04 else f"({value} or {other})"

    def number(self, scope: dict[str, str], depth: int) -> str:
        return self.expr(self.r.choice(TYPES), scope, depth)

    def expr(self, ty: str, scope: dict[str, str], depth: int) -> str:
        r = self.r
        names = [n for n, t in scope.items() if t == ty]
        if depth <= 0 or r.random() < 0.15:
            return r.choice(names) if names and r.random() < 0.75 else self.constant(ty)
        d = depth - 1
        e = lambda t: self.expr(t, scope, d)
        both = lambda: r.choice([("float", "float"), ("float", "int"), ("int", "float"), ("bool", "float")])
        calls = [f for f in self.functions if f[2] == ty]
        if calls and r.random() < 0.12:
            name, params, _ = r.choice(calls)
            return f"{name}({', '.join(e(t) for t in params)})"
        shared = [
            lambda: f"({e(ty)} if {self.condition(scope, d)} else {e(ty)})",
            lambda: f"({e(ty)} {r.choice(['and', 'or'])} {e(ty)})",
            lambda: f"{r.choice(['min', 'max'])}({', '.join(e(ty) for _ in range(r.randint(2, 3)))})",
        ]
        if ty == "int":
            own = [
                lambda: f"({e('int')} {r.choice('+-*')} {e(r.choice(['int', 'int', 'bool']))})",
                lambda: f"({e('int')} {r.choice('+-')} {e('int')})",
                lambda: f"({e('int')} {r.choice(['//', '%'])} {self.divisor('int', scope, d)})",
                lambda: f"({e('int')} {r.choice(['//', '%'])} {r.choice(['2', '3', '8', '10', '-1', '-4', '64', '1'])})",
                lambda: f"({e('int')} {r.choice('&|^')} {e(r.choice(['int', 'bool']))})",
                lambda: f"({e('int')} << {r.choice(['1', '5', '2', '(' + e('int') + ' & 7)'] * 20 + ['62', '-1'])})",
                lambda: f"({e('int')} >> {r.choice(['1', '5', '63', '64', '900', 'abs(' + e('int') + ')'] * 5 + [e('int').removeprefix('-')])})",
                lambda: f"({e('int')} ** {r.choice(['0', '1', '2', '3', '(' + e('int') + ' % 3)'] * 6 + ['(-' + e('bool') + ')'])})",
                lambda: f"({r.choice('-+~')}{e('int')})",
                lambda: f"{r.choice(['abs', 'int'])}({e(r.choice(['int', 'bool']))})",
                lambda: f"{r.choice(['int', 'round'])}({e('float')})",
                lambda: f"({e('bool')} {r.choice('+-*')} {e('bool')})",
            ]
        elif ty == "float":
            own = [
                lambda: "({} {} {})".format(*(lambda t, op: (e(t[0]), op, e(t[1])))(both(), r.choice(["+", "-", "*"]))),
                lambda: f"({e('float')} / {self.divisor(r.choice(TYPES), scope, d)})",
                lambda: f"({e('float')} {r.choice(['//', '%'])} {self.divisor(r.choice(TYPES), scope, d)})",
                lambda: f"({e('int')} {r.choice(['//', '%'])} {self.divisor('float', scope, d)})",
                lambda: f"(abs({e('float')}) ** {r.choice(['0.5', '2', '3.0', '1.5', e('bool')])})",
                lambda: "({} ** {})".format(*(lambda t: (e(t[0]), e(t[1])))(both())) if r.random() < 0.1 else e("float"),
                lambda: f"({e('int')} / {self.divisor(r.choice(['int', 'int', 'bool']), scope, d)})",
                lambda: f"(({e('int')} or 2) ** -{r.randint(1, 3)})",
                lambda: f"({r.choice('-+')}{e('float')})",
                lambda: f"abs({e('float')})",
                lambda: f"float({self.number(scope, d)})",
            ]
        else:
            order = lambda: r.choice(["<", "<=", ">", ">=", "==", "!="])
            own = [
                lambda: f"({self.number(scope, d)} {order()} {self.number(scope, d)})",
                lambda: f"({self.number(scope, d)} {order()} {self.number(scope, d)})",
                lambda: f"({self.number(scope, d)} {order()} {self.number(scope, d)} {order()} {self.without_sets(lambda: self.number(scope, d))})",
                lambda: f"(not {self.condition(scope, d)})",
                lambda: f"({e('bool')} {r.choice('&|^')} {e('bool')})",
                lambda: f"bool({self.number(scope, d)})",
            ]
        return r.choice(own if r.random() < 0.8 else shared)()


CLASSES = """\
from dataclasses import dataclass
from math import sqrt


@dataclass
class D:
    x: int
    f: float
    xs: list[int]
    b: bool = True
    n: D | None = None

    def set(self, x: int) -> int:
        old = self.x
        self.x = x
        return old

    def swap(self, other: D | None) -> D | None:
        old = self.n
        self.n = other
        return old


class N:
    def __init__(self, v: int, next: N | None) -> None:
        self.v = v
        self.next = next
        self.kids: list[N] = []
        self.ds: list[D] = []
        self.fs = [0.5, 1.5]

    def add(self, v: int) -> int:
        self.v += v
        return self.v

    def grow(self, kid: N) -> N:
        self.kids.append(kid)
        self.next = kid
        return self


# Nobody changes the attributes of the following ones, so they don't need to be objects.
@dataclass
class V:
    x: int
    f: float = 0.5

    def plus(self, other: V) -> V:
        return V(self.x ^ other.x, self.f + other.f)

    def best(self, other: V | None) -> V | None:
        if other is None or other.x < self.x:
            return self
        return other if self.f != other.f else None


@dataclass
class W:
    v: V
    xs: list[int]
    d: D | None

    def with_v(self, v: V) -> W:
        return W(v, self.xs, self.d)


class S:
    low: int
    high: int = 7

    def __init__(self, a: int, b: int, n: N | None) -> None:
        if a > b:
            self.low = b
            self.n = n
            return
        self.low = a
        if b < 1000:
            self.high = b
            self.high -= self.low & 3
        self.n = None if n is None else n.next

    def size(self) -> int:
        return self.high ^ self.low

    def moved(self, by: int) -> S:
        return S(self.low, by, self.n)

"""
# The attributes of each class, and its methods with their parameters.
ATTRIBUTES = {
    "D": {"x": "int", "f": "float", "xs": "list[int]", "b": "bool", "n": "D | None"},
    "N": {"v": "int", "next": "N | None", "kids": "list[N]", "ds": "list[D]", "fs": "list[float]"},
    "V": {"x": "int", "f": "float"},
    "W": {"v": "V", "xs": "list[int]", "d": "D | None"},
    "S": {"low": "int", "high": "int", "n": "N | None"},
}
METHODS = {
    "D": {"set": (["int"], "int"), "swap": (["D | None"], "D | None")},
    "N": {"add": (["int"], "int"), "grow": (["N"], "N")},
    "V": {"plus": (["V"], "V"), "best": (["V | None"], "V | None")},
    "W": {"with_v": (["V"], "W")},
    "S": {"size": ([], "int"), "moved": (["int"], "S")},
}
LISTS = ["list[int]", "list[float]", "list[bool]", "list[D]", "list[N]", "list[list[int]]", "list[N | None]"]
LISTS += ["list[V]", "list[W]", "list[S]", "list[V | None]"]
OBJECTS = ["D", "N", "D | None", "N | None", "V", "W", "S", "V | None", "W | None", "S | None"]


class ObjectWriter(Writer):
    """The same with classes and lists. Objects are shared as much as possible, to find mistakes in
    counting their owners."""

    attributes, methods = ATTRIBUTES, METHODS

    def program(self) -> str:
        scope = {}
        for i in range(self.r.randint(1, 4)):
            ty = self.r.choice(TYPES + LISTS + ["D", "N", "V", "W", "S"])
            self.set(f"g{i}", ty, scope, "", 1)
        for i in range(self.r.randint(1, 4)):
            self.function(f"f{i}", dict(scope))
        scope = dict(scope)
        for _ in range(self.r.randint(4, 12)):
            self.statement(scope, 0, False, None, 2)
        for name, params, returns in self.functions:
            args = ", ".join(self.expr(t, scope, 1) for t in params)
            self.lines.append(f"print({self.shown(f'{name}({args})', returns)})")
        for name, ty in scope.items():
            if "|" not in ty:
                self.lines.append(f"print({self.shown(name, ty)})")
        return CLASSES + "\n".join(self.lines) + "\n"

    def shown(self, value: str, ty: str) -> str:
        """An expression that can be printed, unlike an `N` or an `S` itself."""
        if not re.search(r"\b[NS]\b", ty):
            return value
        return f"{value} is None" if "|" in ty and ty[0] != "l" else f"len({value})" if ty[
            0
        ] == "l" else f"{value}.{'v' if ty == 'N' else 'high'}"

    def type(self) -> str:
        return self.r.choice(self.r.choice([TYPES, LISTS, OBJECTS]))

    def function(self, name: str, scope: dict[str, str]) -> None:
        params = [self.type() for _ in range(self.r.randint(0, 4))]
        returns = self.type()
        names = [f"p{i}" for i in range(len(params))]
        listed = ", ".join(f"{n}: {t}" for n, t in zip(names, params))
        self.lines.append(f"def {name}({listed}) -> {returns}:")
        scope |= dict(zip(names, params))
        for _ in range(self.r.randint(1, 5)):
            self.statement(scope, 1, False, returns, 2)
        self.lines.append(f"    return {self.expr(returns, scope, 3)}")
        self.functions.append((name, params, returns))

    def set(self, name: str, ty: str, scope: dict[str, str], pad: str, depth: int) -> None:
        typed = f"{name}: {ty}" if ("|" in ty or "[" in ty) and name not in scope else name
        value = "[]" if ty[0] == "l" and self.r.random() < 0.15 else self.expr(ty, scope, depth)
        self.lines.append(f"{pad}{typed} = {value}")
        scope[name] = ty

    def statement(self, scope: dict[str, str], depth: int, loop: bool, returns: str | None, nest: int) -> None:
        r, pad = self.r, "    " * depth
        if r.random() < 0.35:
            return super().statement(scope, depth, loop, returns, nest)
        kind = r.choice(
            ["set", "set", "set", "put", "put", "list", "list", "list", "none", "for", "walk", "print", "call"]
        )
        objects = [n for n, t in scope.items() if t in ("D", "N")]
        lists = [n for n, t in scope.items() if t[0] == "l"]
        mine = self.mine(scope, depth, returns)
        maybe = [n for n in mine if "|" in scope[n] and scope[n][0] != "l"]
        if kind == "put" and objects:
            place = r.choice(objects)
            name, ty = r.choice(list(self.attributes[scope[place]].items()))
            if ty in ("int", "float") and r.random() < 0.4:
                self.lines.append(f"{pad}{place}.{name} {r.choice('+-*')}= {self.expr(ty, scope, 1)}")
            else:
                self.lines.append(f"{pad}{place}.{name} = {self.expr(ty, scope, 2)}")
        elif kind == "list" and lists:
            self.change_list(r.choice(lists), scope, pad)
        elif kind == "none" and maybe and nest:
            name = r.choice(maybe)
            sure = scope | {name: scope[name].removesuffix(" | None")}
            if r.random() < 0.6:
                self.lines.append(
                    f"{pad}if {r.choice([name, f'{name} is not None', f'{name} is not None and {self.condition(sure, 1)}'])}:"
                )
                self.block(sure, depth + 1, loop, returns, nest - 1)
                if r.random() < 0.3:
                    self.lines.append(f"{pad}else:")
                    self.block(scope, depth + 1, loop, returns, nest - 1)
            else:
                self.lines.append(f"{pad}if {name} is None:")
                self.lines.append(f"{pad}    {name} = {self.expr(sure[name], scope, 2)}")
                self.lines.append(f"{pad}print({self.shown(name, sure[name])})")
        elif kind == "for" and lists and nest:
            self.count += 1
            name, items = f"i{self.count}", r.choice(lists)
            ty = scope[items].removeprefix("list[").removesuffix("]")
            self.lines.append(f"{pad}for {name} in {items}:")
            if r.random() < 0.2:
                # The list may grow during the loop, but not forever.
                self.lines.append(f"{pad}    if len({items}) < 12:")
                self.lines.append(f"{pad}        {items}.append({name})")
            self.lines.append(f"{pad}    if len({items}) > 40:")
            self.lines.append(f"{pad}        break")
            self.block(scope | {name: ty}, depth + 1, True, returns, nest - 1)
        elif kind == "walk" and objects and nest:
            self.count += 1
            name, start = f"w{self.count}", r.choice(objects)
            ty = scope[start]
            self.lines.append(f"{pad}{name}: {ty} | None = {start}")
            self.lines.append(f"{pad}{name}n = 0")
            self.lines.append(f"{pad}while {name} is not None and {name}n < {r.randint(1, 5)}:")
            self.lines.append(f"{pad}    {name}n += 1")
            self.block(scope | {name: ty}, depth + 1, False, returns, nest - 1)
            self.lines.append(f"{pad}    {name} = {name}.{'n' if ty == 'D' else 'next'}")
            scope[name] = f"{ty} | None"
        elif kind == "print":
            ty = self.type()
            self.lines.append(f"{pad}print({self.shown(self.expr(ty, scope, 3), ty)})")
        elif kind == "call" and (objects or self.functions):
            if objects and r.random() < 0.6:
                place = r.choice(objects)
                name, (params, _) = r.choice(list(self.methods[scope[place]].items()))
                name = f"{place}.{name}"
            else:
                name, params, _ = r.choice(self.functions) if self.functions else ("print", [], "")
            self.lines.append(f"{pad}{name}({', '.join(self.expr(t, scope, 2) for t in params)})")
        else:
            if mine and r.random() < 0.6:
                name = r.choice(mine)
                self.set(name, scope[name], scope, pad, 3)
            else:
                self.count += 1
                self.set(f"v{self.count}", self.type(), scope, pad, 3)

    def can_update(self, name: str, pad: str) -> bool:
        """Whether `+=` is allowed here. In a function, it makes the variable a local one."""
        return name[0] != "g" or not pad

    def change_list(self, name: str, scope: dict[str, str], pad: str) -> None:
        r, ty = self.r, scope[name]
        item = ty.removeprefix("list[").removesuffix("]")
        e = lambda t, depth=2: self.expr(t, scope, depth)
        ways = [
            lambda: f"{name}.append({e(item)})",
            lambda: f"{name}.append({e(item)})",
            lambda: f"{name}.insert({e('int', 1)}, {e(item)})",
            lambda: f"{name}.extend({e(ty)})",
            lambda: f"{name} += {e(ty)}" if self.can_update(name, pad) else f"{name}.reverse()",
            lambda: f"{name}.reverse()",
            lambda: f"{name}[{e('int', 1)}:{e('int', 1)}] = {e(ty)}",
            lambda: f"del {name}[{r.choice(['', '1', e('int', 1)])}:{r.choice(['', '-1'])}{r.choice(['', ':2', ':-1'])}]",
            lambda: f"{name}.clear()" if r.random() < 0.3 else f"{name}.append({e(item)})",
            lambda: f"if {name}:\n{pad}    {name}.pop({r.choice(['', '0', '-1', 'len(' + name + ') // 2'])})",
            lambda: f"if {name}:\n{pad}    {name}.remove({name}[{e('int', 1)} % len({name})])",
            lambda: f"if {name}:\n{pad}    {name}[{e('int', 1)} % len({name})] = {e(item)}",
            lambda: f"if {name}:\n{pad}    {name}[{r.choice(['0', '-1'])}] = {e(item)}",
            lambda: f"{name}[{r.randint(-3, 3)}] = {e(item)}" if r.random() < 0.2 else f"{name}.append({e(item)})",
        ]
        if item in TYPES:
            ways.append(lambda: f"{name}.sort()")
        if item in ("int", "float"):
            ways.append(
                lambda: f"if {name}:\n{pad}    {name}[{e('int', 1)} % len({name})] {r.choice('+-*')}= {e(item)}"
            )
        # Lists that contain each other can double in size each time.
        self.lines.append(f"{pad}if len({name}) < 40:")
        self.lines.append(f"{pad}    {r.choice(ways)()}".replace(f"\n{pad}", f"\n{pad}    "))

    def expr(self, ty: str, scope: dict[str, str], depth: int) -> str:
        r = self.r
        if ty in TYPES and r.random() < 0.6:
            return super().expr(ty, scope, depth)
        d = depth - 1
        e = lambda t: self.expr(t, scope, d)
        ways = [lambda n=n: n for n, t in scope.items() if t == ty or t == ty.removesuffix(" | None")] * 2
        for name, owner in scope.items():
            for attribute, of in self.attributes.get(owner, {}).items():
                if of == ty:
                    ways.append(lambda n=name, a=attribute: f"{n}.{a}")
        if depth > 0:
            for name, owner in scope.items():
                for method, (params, of) in self.methods.get(owner, {}).items():
                    if of == ty:
                        ways.append(lambda n=name, m=method, p=params: f"{n}.{m}({', '.join(e(t) for t in p)})")
                if owner == f"list[{ty}]":
                    index = lambda n: r.choice(["0", "-1", f"{e('int')} % len({n})"])
                    ways.append(lambda n=name: f"({n}[{index(n)}] if {n} else {e(ty)})")
                    ways.append(lambda n=name: f"({n}.pop({r.choice(['', '0'])}) if {n} else {e(ty)})")
                    if r.random() < 0.1:
                        ways.append(lambda n=name: f"{n}[{e('int')}]")
                    if ty in TYPES:
                        ways.append(lambda n=name: f"({r.choice(['min', 'max'])}({n}) if len({n}) else {e(ty)})")
            for name, params, returns in self.functions:
                if returns == ty:
                    ways.append(lambda n=name, p=params: f"{n}({', '.join(e(t) for t in p)})")
            if ty == "int":
                for name, owner in scope.items():
                    if owner.startswith("list["):
                        item = owner.removeprefix("list[").removesuffix("]")
                        ways.append(lambda n=name, t=item: f"{n}.count({e(t)})")
                        ways.append(lambda n=name: f"({n}.index({n}[{e('int')} % len({n})]) if {n} else -1)")
        if ways and r.random() < 0.6:
            return r.choice(ways)()
        return self.new(ty, scope, depth, e)

    def known(self, scope: dict[str, str], ty: str) -> str | None:
        """A variable with exactly this type. A plain `None` can't be compared with `==`."""
        names = [n for n, t in scope.items() if t == ty]
        return self.r.choice(names) if names else None

    def new(self, ty: str, scope: dict[str, str], depth: int, e) -> str:
        r = self.r
        lists = [n for n, t in scope.items() if t[0] == "l"]
        some = lambda: r.choice(lists) if lists else "[1]"
        if ty.endswith("| None"):
            maybe = [n for n, t in scope.items() if t == ty and n[0] != "g"]
            if maybe and depth > 0 and r.random() < 0.3:
                name = r.choice(maybe)
                return f"({name} if {name} is not None else {self.expr(ty, scope, depth - 1)})"
            return "None" if depth <= 0 or r.random() < 0.5 else e(ty.removesuffix(" | None"))
        if depth <= 0:
            if ty in TYPES:
                return self.constant(ty)
            # These always have items, because the type of an empty list isn't always known.
            simple = {
                "D": "D(1, 0.5, [])",
                "N": "N(2, None)",
                "V": "V(3)",
                "W": "W(V(4, 0.0), [5], None)",
                "S": "S(6, 8, None)",
            }
            return simple.get(ty) or f"[{self.expr(ty.removeprefix('list[').removesuffix(']'), {}, 0)}]"
        if ty == "D":
            more = r.choice(["", f", {e('bool')}", f", n={e('D | None')}", f", b={e('bool')}, n={e('D | None')}"])
            return f"D({e('int')}, {e('float')}, {e('list[int]')}{more})"
        if ty == "N":
            return f"N({e('int')}, {e('N | None')})"
        if ty == "V":
            return f"V({e('int')}{r.choice(['', ', ' + e('float')])})"
        if ty == "W":
            return f"W({e('V')}, {e('list[int]')}, {e('D | None')})"
        if ty == "S":
            return f"S({e('int')}, {e('int')}, {e('N | None')})"
        if ty == "int":
            whole = [n for n, t in scope.items() if t in ("list[int]", "list[bool]")]
            return r.choice(
                [f"len({some()})", f"sum({r.choice(whole)})" if whole else "2", f"len({e(r.choice(LISTS))})"]
            )
        if ty == "float":
            return r.choice([f"sqrt(abs({e('float')}))", f"sum({e('list[float]')}, {e('float')})"])
        if ty == "bool":
            item = r.choice(TYPES + ["V"])
            same = r.choice(
                ["D", "list[int]", "list[bool]", "list[D]", "list[list[int]]", "V", "W", "list[V]", "list[W]"]
            )
            one = r.choice(["D", "N", "D | None", "N | None"])
            return r.choice([
                f"({e(item)} {r.choice(['in', 'not in'])} {e(f'list[{item}]')})",
                f"({e(same)} {r.choice(['==', '!='])} {e(same)})",
                f"({e('V')} {r.choice(['==', '!='])} {self.known(scope, 'V | None') or e('V')})",
                f"({e(one)} {r.choice(['is', 'is not'])} {e(one)})",
                f"({e(r.choice([o for o in OBJECTS if "|" in o]))} {r.choice(['is', 'is not'])} None)",
                f"bool({some()})",
                f"(not {some()})",
            ])
        item = ty.removeprefix("list[").removesuffix("]")
        self.count += 1
        name = f"c{self.count}"
        inner = scope | {name: "int"}
        ways = [
            lambda: f"[{', '.join(e(item) for _ in range(r.randint(1, 3)))}]",
            lambda: f"[{', '.join(e(item) for _ in range(r.randint(1, 3)))}]",
            lambda: f"([{e(item)}] * {r.choice(['0', '1', '2', '3', '-1'])})",
            lambda: f"[{self.expr(item, inner, depth - 1)} for {name} in range({r.randint(0, 5)})]",
            lambda: f"[{self.expr(item, inner, 0)} for {name} in range(6) if {self.condition(inner, 1)}]",
        ]
        if "|" not in item:
            # Otherwise nothing would say which type the items can have besides `None`.
            ways += [lambda: f"({e(ty)} + {e(ty)})", lambda: f"{e(ty)}.copy()", lambda: f"list({e(ty)})"]
        if item in TYPES:
            ways.append(lambda: f"sorted({e(ty)})")
        if item == "int":
            ways.append(lambda: f"list(range({r.randint(-2, 6)}))")
        same = [n for n, t in scope.items() if t == ty]
        if same:
            over = scope | {name: item}
            ways.append(lambda: f"[{self.expr(item, over, depth - 1)} for {name} in {r.choice(same)}]")
            ways.append(lambda: f"[{name} for {name} in {r.choice(same)} if {self.condition(over, 1)}]")
        return r.choice(ways)()


FUNCTIONS = '''\
from collections.abc import Callable, Iterator
'''
HANDLERS = '''\
def twice(f: Callable[[int], int]) -> Callable[[int], int]:
    def inner(x: int) -> int:
        return f(f(x) % 1000)

    return inner


def told(text: str) -> Callable[[Callable[[int], int]], Callable[[int], int]]:
    def wrap(f: Callable[[int], int]) -> Callable[[int], int]:
        count = 0

        def inner(x: int) -> int:
            nonlocal count
            count += 1
            print(text, count, x)
            return f(x)

        return inner

    return wrap


def kept(f: Callable[[int], int]) -> Callable[[int], int]:
    seen: dict[int, int] = {}

    def inner(x: int) -> int:
        if x not in seen:
            seen[x] = f(x)
        return seen[x]

    return inner


class H:
    def __init__(self, f: Callable[[int], int], start: int) -> None:
        self.f = f
        self.all: list[Callable[[int], int]] = [f]
        self.last: Callable[[], int] | None = None
        self.total = start

    def on(self, f: Callable[[int], int]) -> Callable[[int], int]:
        self.all.append(f)
        return f

    def fire(self, x: int) -> int:
        for f in self.all:
            self.total ^= f(x)
        return self.total

    def adder(self, by: int) -> Callable[[int], int]:
        def add(x: int) -> int:
            self.total += by
            return self.total - x

        return add

    def keep(self) -> Callable[[], int]:
        self.last = lambda: self.total
        return self.last


'''
# Function types by a short name: the parameters and the result.
CALLABLES = {
    "F0": ([], "int"),
    "F1": (["int"], "int"),
    "F2": (["int", "int"], "int"),
    "F3": (["float"], "float"),
    "F4": (["int"], "bool"),
    "F5": (["D"], "int"),
    "F6": (["int"], "None"),
    "F7": (["str"], "str"),
    "F8": (["list[int]"], "int"),
    "F9": (["F1"], "F1"),
}
BUILT_IN = {"F1": ["abs"], "F2": ["max", "min"], "F3": ["abs"], "F7": ["str.upper", "str.strip"], "F8": ["len", "sum"]}


class FunctionWriter(ObjectWriter):
    """The same with functions as values, the variables that they capture, and `:=`.

    A closure never sees places where a function can change, such as an attribute or a list of
    functions. Otherwise it could call itself, and most programs would never end."""

    attributes = ATTRIBUTES | {"H": {"total": "int", "f": "F1"}}
    methods = METHODS | {
        "H": {"fire": (["int"], "int"), "adder": (["int"], "F1"), "on": (["F1"], "F1"), "keep": ([], "F0")}
    }

    def __init__(self, seed: int):
        super().__init__(seed)
        # The variables that the current function can't set, the types of variables without any test
        # for `None`, and the type that a generator yields.
        self.foreign: set[str] = set()
        self.declared: dict[str, str] = {}
        self.yields: str | None = None
        self.level, self.can_set = 0, True
        # The variables that the current function declares as `global`.
        self.of_module: set[str] = set()
        self.generators: list[tuple[str, list[str], str]] = []

    def program(self) -> str:
        r, scope = self.r, {}
        for i in range(r.randint(1, 4)):
            self.set(f"g{i}", r.choice(TYPES + LISTS + ["D", "N", "V", "S", "str"]), scope, "", 1)
        for i in range(r.randint(2, 5)):
            self.function(f"f{i}", dict(scope))
        for _ in range(r.randint(4, 12)):
            self.statement(scope, 0, False, None, 2)
        for name, params, returns in self.functions:
            args = ", ".join(self.expr(t, scope, 1) for t in params)
            self.lines.append(f"print({self.shown(f'{name}({args})', returns, scope)})")
        for name, ty in scope.items():
            if "|" not in ty:
                self.lines.append(f"print({self.shown(name, ty, scope)})")
        return FUNCTIONS + CLASSES + HANDLERS + "\n".join(self.lines) + "\n"

    def type(self) -> str:
        r = self.r
        if r.random() < 0.6:
            return super().type()
        return r.choice(["str", "H", "F1 | None", "fs[F0]", "fs[F1]", *CALLABLES])

    def written(self, ty: str) -> str:
        """A type as it is written in the program."""

        def one(found: re.Match[str]) -> str:
            params, returns = CALLABLES[found[0]]
            return f"Callable[[{', '.join(self.written(p) for p in params)}], {returns and self.written(returns)}]"

        return re.sub(r"\bF\d\b", one, ty).replace("fs[", "list[")

    def shown(self, value: str, ty: str, scope: dict[str, str] | None = None) -> str:
        if ty in CALLABLES:
            params, returns = CALLABLES[ty]
            if value.startswith("lambda") and any(p in CALLABLES for p in params):
                return "0"
            args = ", ".join(self.expr(p, scope or {}, 0) for p in params)
            value = f"({value})" if value.startswith("lambda") else value
            return self.shown(f"{value}({args})", returns, scope)
        if ty == "H":
            return f"{value}.total"
        if ty.startswith("fs["):
            return "0" if value.startswith("[") else f"len({value})"
        if ty == "F1 | None":
            return f"{value} is None" if value in (scope or {}) else "0"
        return super().shown(value, ty)

    def mine(self, scope: dict[str, str], depth: int, returns: str | None) -> list[str]:
        hidden = self.of_module if self.level else ()
        return [n for n in scope if n not in self.foreign and n not in hidden and n[0] not in "acnr"]

    def block(self, scope: dict[str, str], depth: int, loop: bool, returns: str | None, nest: int) -> None:
        start = len(self.lines)
        super().block(scope, depth, loop, returns, nest)
        if len(self.lines) == start:
            self.lines.append("    " * depth + "pass")

    def can_update(self, name: str, pad: str) -> bool:
        return name in self.mine({name: ""}, self.level, None)

    def without_sets(self, write):
        before, self.can_set = self.can_set, False
        value = write()
        self.can_set = before
        return value

    def closed(self, scope: dict[str, str], *, is_lambda: bool = False) -> dict[str, str]:
        """The variables that an inner function sees."""
        # A `while` that goes from one object to the next changes its `w`, which can be `None` then.
        maybe = lambda n, t: f"{t} | None" if re.fullmatch(r"w\d+", n) and "|" not in t else t
        seen = {n: maybe(n, self.declared.get(n, t)) for n, t in scope.items()}
        return {n: t for n, t in seen.items() if t != "H" and t[:2] != "fs" and not (is_lambda and n[0] == "c")}

    def set(self, name: str, ty: str, scope: dict[str, str], pad: str, depth: int) -> None:
        declared = self.declared.setdefault(name, ty)
        is_new = name not in scope and name not in self.foreign
        value = "[]" if ty[0] == "l" and self.r.random() < 0.15 else self.expr(ty, scope, depth)
        is_typed = re.search(r"[|\[]|F\d", declared) and is_new
        if is_typed and declared in CALLABLES and scope.get(value) == declared and self.r.random() < 0.7:
            is_typed = False
        self.lines.append(f"{pad}{name}: {self.written(declared)} = {value}" if is_typed else f"{pad}{name} = {value}")
        scope[name] = ty

    def clear(self, ty: str, scope: dict[str, str], depth: int) -> str:
        """A value whose type is clear without any context, for a name that has no type yet."""
        if "|" not in ty and "F" not in ty:
            return self.expr(ty, scope, depth)
        names = [n for n, t in scope.items() if t == ty]
        if names and self.r.random() < 0.7:
            return self.r.choice(names)
        base = ty.removesuffix(" | None")
        if base in CALLABLES:
            return f"H(lambda a: a, 1).{'f' if '|' not in ty else 'last'}"
        return f"D(1, 0.5, [2], n={self.expr('D | None', scope, depth - 1)}).n" if base == "D" else f"V(3).best({self.expr(ty, scope, depth - 1)})"

    def new_name(self, letter: str = "v") -> str:
        self.count += 1
        return f"{letter}{self.count}"

    def function(self, name: str, scope: dict[str, str]) -> None:
        r = self.r
        if r.random() < 0.2:
            name = name.replace("f", "y")
            params, item = [
                r.choice(["int", "float", "D", "F1", "list[int]"]) for _ in range(r.randint(0, 2))
            ], r.choice(["int", "int", "D", "str"])
            self.define(name, params, f"Iterator[{item}]", scope, "", yields=item)
            self.generators.append((name, params, item))
        elif r.random() < 0.25:
            self.decorated(name, scope, "")
            self.functions.append((name, ["int"], "int"))
        else:
            params, returns = [self.type() for _ in range(r.randint(0, 3))], self.type()
            self.define(name, params, returns, scope, "", more=r.random() < 0.2)
            self.functions.append((name, params, returns))

    def decorated(self, name: str, scope: dict[str, str], pad: str) -> None:
        r = self.r
        own = [n for n, t in scope.items() if t == "F9"]
        for _ in range(r.choice([1, 1, 2, 3])):
            self.lines.append(f"{pad}@{r.choice(['twice', 'kept', 'told(' + repr(r.choice(['a', 'b'])) + ')', *own])}")
        self.define(name, ["int"], "int", scope, pad)

    def define(
        self,
        name: str,
        params: list[str],
        returns: str,
        scope: dict[str, str],
        pad: str,
        *,
        yields: str | None = None,
        changes: list[str] = [],
        nest: int = 2,
        more: bool = False,
    ) -> None:
        """A whole function. It can set the variables in `changes`, which are outside of it."""
        r = self.r
        names = [self.new_name("p") for _ in params]
        listed = [f"{n}: {self.written(t)}" for n, t in zip(names, params)]
        if more:
            extra = self.new_name("p")
            listed.append(f"{extra}: int = {self.without_sets(lambda: self.expr('int', scope, 1))}")
            names, params = names + [extra], params + ["int"]
        self.lines.append(f"{pad}def {name}({', '.join(listed)}) -> {self.written(returns)}:")
        depth = len(pad) // 4 + 1
        if changes:
            self.lines.append(f"{pad}    {'nonlocal' if self.level else 'global'} {', '.join(changes)}")
        before = (self.foreign, self.yields, self.can_set, self.closing, self.of_module)
        if not self.level:
            self.of_module = {*changes}
        self.foreign, self.yields, self.can_set, self.closing = {*scope} - {*changes}, yields, True, 0
        self.level += 1
        inner = scope | dict(zip(names, params))
        self.declared |= dict(zip(names, params))
        result, start = "None" if yields else returns, len(self.lines)
        for _ in range(r.randint(1, 4)):
            self.statement(inner, depth, False, result, nest)
        if yields:
            self.lines.append(f"{pad}    yield {self.expr(yields, inner, 2)}")
        elif returns != "None":
            self.lines.append(f"{pad}    return {self.expr(returns, inner, 3)}")
        if len(self.lines) == start:
            self.lines.append(f"{pad}    pass")
        self.level -= 1
        self.foreign, self.yields, self.can_set, self.closing, self.of_module = before

    def inner_function(self, scope: dict[str, str], pad: str, returns: str | None, nest: int, ty: str = "") -> str:
        """A function inside of other code, which can change variables around it."""
        r = self.r
        ty = ty or r.choice([*CALLABLES])
        name = self.new_name("n")
        own = [n for n in self.mine(scope, len(pad) // 4, returns) if n[0] != "p" or self.level]
        own = [
            n
            for n in own
            if self.declared.get(n) in TYPES + LISTS + ["str"] or "| None" in self.declared.get(
                n, ""
            ) and r.random() < 0.05
        ]
        changes = r.sample(own, min(len(own), r.choice([0, 1, 1, 2])))
        params, result = CALLABLES[ty]
        seen = self.closed(scope)
        if ty == "F1" and r.random() < 0.2:
            self.decorated(name, seen, pad)
        else:
            self.define(name, params, result, seen, pad, changes=changes, nest=nest - 1, more=r.random() < 0.15)
        scope[name] = self.declared[name] = ty
        return name

    def lambda_of(self, ty: str, scope: dict[str, str], depth: int) -> str:
        r = self.r
        params, returns = CALLABLES[ty]
        if returns == "None":
            lists = [n for n, t in self.closed(scope, is_lambda=True).items() if t == "list[int]"]
            return f"{r.choice(lists)}.append" if lists else "lambda a: print(a)"
        names = [self.new_name("a") for _ in params]
        inner = self.closed(scope, is_lambda=True) | dict(zip(names, params))
        self.declared |= dict(zip(names, params))
        listed = list(names)
        if r.random() < 0.25 and self.level + depth > 0:
            # The default keeps the current value of the variable, as in `i=i`.
            kept = [n for n, t in scope.items() if t in TYPES + LISTS]
            name = r.choice(kept) if kept and r.random() < 0.6 else self.new_name("a")
            of = scope[name] if name in kept else r.choice(TYPES)
            value = name if name in kept else self.without_sets(lambda: self.expr(of, scope, 1))
            listed.append(f"{name}={value}")
            inner[name] = of
        body = self.without_sets(lambda: self.expr(returns, inner, max(depth, 1)))
        return f"lambda {', '.join(listed)}: {body}".replace("lambda :", "lambda:")

    def callable(self, ty: str, scope: dict[str, str], depth: int) -> str:
        """A value of this function type that needs no computation."""
        r = self.r
        ways = [n for n, t in scope.items() if t == ty] * 2 + BUILT_IN.get(ty, [])
        ways += [name for name, params, returns in self.functions if (params, returns) == CALLABLES[ty]]
        for name, owner in scope.items():
            ways += [f"{name}.{m}" for m, of in self.methods.get(owner, {}).items() if of == CALLABLES[ty]]
        return r.choice(ways) if ways and r.random() < 0.6 else self.lambda_of(ty, scope, depth - 1)

    def statement(self, scope: dict[str, str], depth: int, loop: bool, returns: str | None, nest: int) -> None:
        r, pad = self.r, "    " * depth
        if self.yields and r.random() < 0.3 and not self.closing:
            self.lines.append(f"{pad}yield {self.expr(self.yields, scope, 2)}")
            return
        if r.random() < 0.5:
            return super().statement(scope, depth, loop, returns, nest)
        kinds = [
            "def", "def", "late", "deep", "keep", "keep", "call", "call", "handler", "unpack", "sort", "over", "plain"
        ]
        kinds += ["if", "if", "while", "any", "next", "chunks", "parts", "copy", "copy"]
        kind = r.choice(kinds)
        if self.level > 2 and kind in ("def", "late", "deep", "keep"):
            kind = "call"
        lists = {n: t for n, t in scope.items() if t[0] == "l"}
        e = lambda ty, d=2: self.expr(ty, scope, d)
        if kind == "def" and nest:
            name = self.inner_function(scope, pad, returns, nest)
            if r.random() < 0.7:
                self.print_call(name, scope, pad)
        elif kind == "late" and nest:
            # The function reads a variable that only gets a value after its definition.
            later, name, ty = self.new_name(), self.new_name("n"), r.choice(["int", "D", "list[int]", "str"])
            self.declared[later] = ty
            seen = self.closed(scope) | {later: ty}
            self.define(name, [], "int", seen, pad, nest=0)
            for _ in range(r.choice([1, 2])):
                self.set(later, ty, scope, pad, 2)
                self.lines.append(f"{pad}print({name}())")
            scope[name] = self.declared[name] = "F0"
        elif kind == "deep" and nest:
            self.recursive(scope, pad, returns)
        elif kind == "keep" and nest:
            self.keep_in_rounds(scope, pad, returns)
        elif kind == "call":
            names = [n for n, t in scope.items() if t in CALLABLES]
            if names:
                self.print_call(r.choice(names), scope, pad)
        elif kind == "handler":
            names = [n for n, t in scope.items() if t == "H"]
            if not names:
                name = self.new_name()
                self.set(name, "H", scope, pad, 2)
                names = [name]
            name = r.choice(names)
            ways = [f"{name}.f = {self.callable('F1', scope, 2)}", f"{name}.on({self.callable('F1', scope, 2)})"]
            ways += [
                f"{name}.last = {self.callable('F0', scope, 2)}",
                f"print({name}.fire({e('int')}), {name}.f({e('int')}))",
            ]
            ways += [
                f"print({name}.last() if {name}.last is not None else {e('int')})",
                f"{name}.total {r.choice('+-^')}= {e('int')}",
            ]
            self.lines.append(f"{pad}{r.choice(ways)}")
        elif kind == "unpack":
            self.unpack(scope, pad)
        elif kind == "sort" and lists:
            name = r.choice([*lists])
            if name not in self.foreign or name[0] != "g":
                # Reading a list during its own sort is undefined, so a `key` calls no functions.
                functions, self.functions = self.functions, []
                key = self.key(lists[name][5:-1], {})
                self.functions = functions
                self.lines.append(f"{pad}{name}.sort(key={key}{r.choice(['', ', reverse=True'])})")
        elif kind == "copy":
            # Two names for the same value, and `+=` for one of them.
            small = [n for n, t in scope.items() if t in ("int", "float", "str", "list[int]")]
            if small:
                source, name = r.choice(
                    [n for n in small if scope[n] in ("str", "list[int]")] or small
                ), self.new_name()
                ty = self.declared[name] = scope[source]
                value = e(ty)
                self.lines.append(f"{pad}{name} = {source}")
                self.lines.append(f"{pad}{name} += {value if ty in TYPES else f'({value})[:9]'}")
                self.lines.append(f"{pad}print({name}, {source})")
                self.lines.append(f"{pad}{name} = {name}[:20]" if ty == "str" else f"{pad}{name} = {name}")
                scope[name] = ty
        elif kind == "over" and nest:
            name, (items, ty) = self.new_name("i"), self.source(scope)
            self.lines.append(f"{pad}for {name} in {items}:")
            self.block(scope | {name: ty}, depth + 1, True, returns, nest - 1)
        elif kind == "plain":
            # A `lambda` whose types only follow from its calls.
            name, a = self.new_name("n"), self.new_name("a")
            inner = {n: t for n, t in self.closed(scope).items() if t in TYPES} | {a: "int"}
            self.lines.append(
                f"{pad}{name} = lambda {a}: {self.without_sets(lambda: Writer.expr(self, r.choice(TYPES), inner, 2))}"
            )
            for _ in range(r.choice([1, 2])):
                self.lines.append(f"{pad}print({name}({e('int')}))")
        elif kind in ("if", "while", "any", "next", "chunks", "parts") and nest:
            self.named(kind, scope, depth, loop, returns, nest)

    def print_call(self, name: str, scope: dict[str, str], pad: str) -> None:
        params, returns = CALLABLES[scope[name]]
        call = f"{name}({', '.join(self.expr(p, scope, 2) for p in params)})"
        self.lines.append(f"{pad}{call}" if returns == "None" else f"{pad}print({self.shown(call, returns, scope)})")

    def recursive(self, scope: dict[str, str], pad: str, returns: str | None) -> None:
        """A function that calls itself, a few times."""
        name, a = self.new_name("r"), self.new_name("p")
        own = [n for n in self.mine(scope, len(pad) // 4, returns) if self.declared.get(n) in TYPES]
        change = self.r.choice(own) if own and self.r.random() < 0.5 else None
        inner = self.closed(scope) | {a: "int"}
        self.declared[a] = "int"
        self.lines.append(f"{pad}def {name}({a}: int) -> int:")
        self.level += 1
        before = self.foreign, self.can_set
        self.foreign, self.can_set = {*inner}, False
        if change:
            self.lines.append(f"{pad}    {'nonlocal' if self.level > 1 else 'global'} {change}")
            self.lines.append(f"{pad}    {change} = {self.expr(self.declared[change], inner, 2)}")
        self.lines.append(f"{pad}    if {a} <= 0:")
        self.lines.append(f"{pad}        return {self.expr('int', inner, 1)}")
        calls = f"{name}({a} - 1)" + self.r.choice(["", "", f" ^ {name}({a} - 2)"])
        self.lines.append(f"{pad}    return {self.expr('int', inner, 1)} {self.r.choice('+-^')} {calls}")
        self.foreign, self.can_set = before
        self.level -= 1
        self.lines.append(f"{pad}print({name}({self.r.randint(0, 6)}))")

    def keep_in_rounds(self, scope: dict[str, str], pad: str, returns: str | None) -> None:
        """Functions that are created in a loop, and called after it."""
        r = self.r
        kept, name, ty = self.new_name(), self.new_name("i"), r.choice(["F0", "F1"])
        if r.random() < 0.3:
            c = self.new_name("c")
            more = f"{c}={c}" if ty == "F0" else f"a, {c}={c}"
            body = self.without_sets(lambda: self.expr("int", self.closed(scope, is_lambda=True) | {c: "int"}, 2))
            self.lines.append(
                f"{pad}{kept}: {self.written(f'fs[{ty}]')} = [lambda {more}: {body} for {c} in range({r.randint(0, 4)})]"
            )
        else:
            self.lines.append(f"{pad}{kept}: {self.written(f'fs[{ty}]')} = []")
            items, of = self.source(scope)
            self.lines.append(f"{pad}for {name} in {items}:")
            inner = scope | {name: of}
            if r.random() < 0.5:
                self.set(self.new_name(), r.choice(TYPES + ["D", "str"]), inner, pad + "    ", 2)
            value = self.inner_function(inner, pad + "    ", returns, 1, ty) if r.random() < 0.5 else self.lambda_of(
                ty, inner, 2
            )
            self.lines.append(f"{pad}    if len({kept}) < 9:")
            self.lines.append(f"{pad}        {kept}.append({value})")
        call, f = "" if ty == "F0" else self.expr("int", scope, 0), self.new_name("c")
        self.lines.append(f"{pad}print([{f}({call}) for {f} in {kept}])")
        scope[kept] = self.declared[kept] = f"fs[{ty}]"

    def key(self, item: str, scope: dict[str, str]) -> str:
        r = self.r
        fitting = [f for f, (params, returns) in CALLABLES.items() if params == [item] and returns in TYPES + ["str"]]
        if fitting and r.random() < 0.4:
            return self.callable(r.choice(fitting), scope, 1)
        a = self.new_name("a")
        inner = self.closed(scope, is_lambda=True) | {a: item}
        self.declared[a] = item
        parts = [
            self.without_sets(lambda: self.expr(r.choice(["int", "int", "bool", "str"]), inner, 2))
            for _ in range(r.choice([1, 1, 2]))
        ]
        return f"lambda {a}: {parts[0] if len(parts) == 1 else '(' + ', '.join(parts) + ')'}"

    def source(self, scope: dict[str, str]) -> tuple[str, str]:
        """Something to loop over, and the type of its items. It never has a `:=`."""
        r = self.r
        lists = [n for n, t in scope.items() if t[0] == "l" and "|" not in t]
        ways = [lambda: (f"range({r.randint(0, 5)})", "int")]
        if lists:
            some = lambda: (lambda n: (f"{n}[:9]", scope[n][5:-1]))(r.choice(lists))
            ways.append(some)
            fitting = [
                f
                for f, (params, _) in CALLABLES.items()
                if params in (["int"], ["D"], ["float"]) and CALLABLES[f][1] != "None"
            ]
            maps = [(n, f) for n in lists for f in fitting if CALLABLES[f][0] == [scope[n][5:-1]]]
            if maps:

                def mapped() -> tuple[str, str]:
                    n, f = r.choice(maps)
                    return f"map({self.without_sets(lambda: self.callable(f, scope, 1))}, {n}[:9])", CALLABLES[f][1]

                ways += [mapped, mapped]
                whole = [n for n in lists if scope[n] == "list[int]"]
                if whole:
                    kept = lambda: self.without_sets(lambda: r.choice(["None", self.callable("F4", scope, 1)]))
                    ways.append(lambda: (f"filter({kept()}, {r.choice(whole)}[:9])", "int"))
                    both = lambda: self.without_sets(lambda: self.callable("F2", scope, 1))
                    ways.append(lambda: (f"map({both()}, {r.choice(whole)}[:9], {r.choice(whole)}[:9])", "int"))
        for name, params, item in self.generators:
            args = lambda p: self.without_sets(lambda: ", ".join(self.expr(t, scope, 1) for t in p))
            ways.append(lambda n=name, p=params, i=item: (f"{n}({args(p)})", i))
        return r.choice(ways)()

    def unpack(self, scope: dict[str, str], pad: str) -> None:
        r = self.r
        a, b, c = self.new_name(), self.new_name(), self.new_name("c")
        ty = r.choice(["int", "D", "str", "float"])
        fitting = [f for f, (params, returns) in CALLABLES.items() if params == ["int"] and returns == ty]
        if fitting and r.random() < 0.5:
            items = f"map({self.callable(r.choice(fitting), scope, 1)}, [{self.expr('int', scope, 1)}, {self.expr('int', scope, 1)}])"
        else:
            body = self.expr(ty, scope | {c: "int"}, 2)
            items = f"({body} for {c} in range({r.choice([2] * 9 + [1, 3])}))"
        if r.random() < 0.2 and ty != "D":
            self.lines.append(f"{pad}{a}, *{b} = {items}")
            scope[a], scope[b] = ty, f"list[{ty}]" if ty in TYPES else "ls"
            if ty not in TYPES:
                del scope[b]
        else:
            self.lines.append(f"{pad}{a}, {b} = {items}")
            scope[a] = scope[b] = ty
        self.declared |= {n: scope[n] for n in (a, b) if n in scope}

    def named(self, kind: str, scope: dict[str, str], depth: int, loop: bool, returns: str | None, nest: int) -> None:
        """Statements around a `:=` that sets a new variable."""
        r, pad = self.r, "    " * depth
        name, c = self.new_name(), self.new_name("c")
        e = lambda ty, d=2: self.expr(ty, scope, d)
        ty = r.choice(["int", "int", "float", "str", "list[int]", "D | None", "V | None", "bool"])
        sure = ty.removesuffix(" | None")
        self.declared[name] = ty
        compare = lambda v: f"({v}) {r.choice(['<', '>', '==', '!='])} {e(ty, 1)}" if ty in (
            *TYPES, "str"
        ) else f"({v})"
        if kind == "if":
            value = f"{name} := {self.clear(ty, scope, 2)}"
            test, yes, no = r.choice([
                (value, {name: sure}, {name: ty}),
                (f"({value}) is not None", {name: sure}, {name: ty}),
                (compare(value), {name: ty if ty in (*TYPES, "str") else sure}, {name: ty}),
                (f"not ({value})", {name: ty}, {name: sure}),
                (f"{self.condition(scope, 1)} and ({value})", {name: sure}, {}),
                (f"({value}) and {self.condition(scope | {name: sure}, 1)}", {name: sure}, {name: ty}),
                (f"{self.condition(scope, 1)} or not ({value})", {}, {name: sure}),
                (f"({value}) is None or {self.condition(scope | {name: sure}, 1)}", {name: ty}, {name: sure}),
            ] if "|" in ty else [
                (value, {name: ty}, {name: ty}),
                (compare(value), {name: ty}, {name: ty}),
                (f"{self.condition(scope, 1)} and {compare(value)}", {name: ty}, {}),
                (f"{compare(value)} and {self.condition(scope | {name: ty}, 1)}", {name: ty}, {name: ty}),
                (f"{self.condition(scope, 1)} or {compare(value)}", {}, {name: ty}),
                (f"not ({self.condition(scope, 1)} and {compare(value)})", {}, {name: ty}),
            ])
            word = "if"
            if r.random() < 0.3:
                self.lines.append(f"{pad}if {self.condition(scope, 1)}:")
                self.block(scope, depth + 1, loop, returns, nest - 1)
                word = "elif"
            else:
                # If both branches set it, it is set after them.
                scope |= {name: ty} if name in yes and name in no else {}
            self.lines.append(f"{pad}{word} {test}:")
            self.block(scope | yes, depth + 1, loop, returns, nest - 1)
            if r.random() < 0.6:
                self.lines.append(f"{pad}else:")
                self.block(scope | no, depth + 1, loop, returns, nest - 1)
        elif kind == "while":
            count, most = self.new_name("i"), r.randint(1, 5)
            test = r.choice([f"({count} := {count} + 1) < {most}", f"not ({count} := {count} + 1) >= {most}"])
            is_sure = r.random() < 0.5
            if r.random() < 0.6:
                more = compare(f"{name} := {self.clear(ty, scope, 2)}")
                test = f"{test} and {more}"
                is_sure = True
            self.lines.append(f"{pad}{count} = 0")
            self.lines.append(f"{pad}while {test}:")
            self.declared[count] = "int"
            inner = scope | ({name: sure if "|" in ty else ty} if ":= " in test and f"{name} :=" in test else {})
            self.block(inner, depth + 1, True, returns, nest - 1)
            if r.random() < 0.3:
                self.lines.append(f"{pad}else:")
                self.block(scope, depth + 1, False, returns, nest - 1)
            scope[count] = "int"
        elif kind == "chunks":
            rest = self.new_name("c")
            self.lines.append(f"{pad}{rest} = {e('list[int]')}[:9]")
            self.lines.append(f"{pad}while {name} := {rest}[:{r.randint(1, 3)}]:")
            self.lines.append(f"{pad}    {rest} = {rest}[len({name}):]")
            self.declared[name] = "list[int]"
            self.block(scope | {name: "list[int]"}, depth + 1, True, returns, nest - 1)
            scope[name] = "list[int]"
            self.lines.append(f"{pad}print({rest}, {name})")
        elif kind == "any":
            items, of = self.source(scope)
            inner = scope | {c: of}
            ty = r.choice(["int", "float", "str", "D | None", "V | None"])
            sure = ty.removesuffix(" | None")
            self.declared[name] = ty
            value = f"{name} := {self.clear(ty, inner, 2)}"
            clause = f" if {self.condition(inner, 1)}" if r.random() < 0.3 else ""
            if "|" in ty:
                test, positive = r.choice([f"({value})", f"({value}) is not None"]), True
            else:
                positive = r.random() < 0.6
                test = f"({value}) {r.choice(['<', '>', '=='])} {self.expr(ty, inner, 1)}"
            whole = f"{'any' if positive else 'all'}({test} for {c} in {items}{clause})"
            if r.random() < 0.2 and self.condition:
                whole = f"{whole} and {self.condition(scope, 1)}" if positive else whole
            there, gone = scope | {name: sure if positive else ty}, scope
            self.lines.append(f"{pad}if {whole}:")
            self.block(there if positive else gone, depth + 1, loop, returns, nest - 1)
            self.lines.append(f"{pad}else:")
            self.block(gone if positive else there, depth + 1, loop, returns, nest - 1)
        elif kind == "next":
            items, of = self.source(scope)
            ty = r.choice(["int", "float", "str", "D"])
            self.declared[name] = ty
            inner = scope | {c: of}
            result, start = self.new_name(), r.random() < 0.7
            if start:
                self.lines.append(f"{pad}{name} = {e(ty, 1)}")
            self.lines.append(
                f"{pad}{result} = next(({name} for {c} in {items} if ({name} := {self.expr(ty, inner, 2)})), {self.without_sets(lambda: e(ty, 1))})"
            )
            scope[result] = self.declared[result] = ty
            if start:
                scope[name] = ty
                self.lines.append(f"{pad}print({self.shown(name, ty, scope)}, {self.shown(result, ty, scope)})")
        else:
            # Parts of one expression that read variables which earlier parts have set.
            ty = r.choice(["int", "float", "str", "D"])
            self.declared[name] = ty
            there = scope | {name: ty}
            first = f"{name} := {e(ty)}"
            use = lambda t="int": self.expr(t, there, 2)
            shown = lambda: self.shown(name, ty, there)
            same = f"({first}) {'is' if ty == 'D' else '=='} {name}"
            self.lines.append(pad + r.choice([
                f"print({same}, {use()}, {shown()})",
                f"print({self.shown(f'[{first}, {self.expr(ty, there, 1)}][{use()} % 2]', ty)}, {shown()})",
                f"print(f\"{{{same}}} {{{use()}}}\", {shown()})",
                f"{self.new_name('u')} = (({first}), {use()}, {use('float')})",
                f"print([{same}, {use('bool')}], {{{use()}: {use('str')}}})",
                f"print({use('int') if False else '1'} if ({first}) else 2, {shown()})",
            ]))
            scope[name] = ty

    def condition(self, scope: dict[str, str], depth: int) -> str:
        texts = [n for n, t in scope.items() if t == "str" or t[0] == "l"]
        return self.r.choice(texts) if texts and self.r.random() < 0.05 else super().condition(scope, depth)

    def expr(self, ty: str, scope: dict[str, str], depth: int) -> str:
        r = self.r
        if ty == "None":
            return "None"
        if self.can_set and r.random() < 0.05:
            own = [
                n
                for n in self.mine(scope, self.level, None)
                if scope[n] == ty and self.declared.get(n) == ty and n[0] != "i"
            ]
            if own and (ty not in CALLABLES or r.random() < 0.3):
                # The value and everything around it can read the variable that is set.
                name = r.choice(own)
                return f"({name} := {self.expr(ty, scope, depth - 1)})"
        if depth > 0 and r.random() < 0.18:
            d = depth - 1
            e = lambda t: self.expr(t, scope, d)
            ways = []
            for name, owner in scope.items():
                if owner in CALLABLES and CALLABLES[owner][1] == ty:
                    ways.append(lambda n=name, o=owner: f"{n}({', '.join(e(p) for p in CALLABLES[o][0])})")
                if owner[:2] == "fs" and CALLABLES[owner[3:-1]][1] == ty:
                    ways.append(
                        lambda n=name, o=owner[
                            3:-1
                        ]: f"({n}[-1]({', '.join(e(p) for p in CALLABLES[o][0])}) if {n} else {e(ty)})"
                    )
                if owner == ty + " | None" and ty in CALLABLES:
                    ways.append(lambda n=name: f"({n} if {n} is not None else {e(ty)})")
            if ty in TYPES + LISTS and depth > 1:
                ways += [lambda: self.gathered(ty, scope, d)] * 2
            if ty in ("int", "float", "str", "D") and self.can_set:
                ways.append(lambda: self.chosen(ty, scope, d))
            if ways:
                return r.choice(ways)()
        return super().expr(ty, scope, depth)

    def chosen(self, ty: str, scope: dict[str, str], depth: int) -> str:
        """An expression like `x if (x := ...) else y`."""
        name = self.new_name()
        maybe = self.r.random() < 0.5 and ty == "D"
        self.declared[name] = "D | None" if maybe else ty
        first = f"{name} := {self.clear(self.declared[name], scope, depth)}"
        test = f"({first}) is not None" if maybe else f"({first})"
        there = scope | {name: ty}
        return f"({self.expr(ty, there, 1)} if {test} else {self.expr(ty, scope if maybe else there, 1)})"

    def gathered(self, ty: str, scope: dict[str, str], depth: int) -> str:
        """A value that is made from all items of something."""
        r = self.r
        c = self.new_name("c")
        items, of = self.source(scope)
        inner = scope | {c: of}
        clause = f" if {self.condition(inner, 1)}" if r.random() < 0.3 else ""
        if ty == "bool":
            return f"{r.choice(['any', 'all'])}({self.condition(inner, 1)} for {c} in {items}{clause})"
        if ty == "int":
            return r.choice([f"sum({self.expr('int', inner, 1)} for {c} in {items}{clause})", f"len(list({items}))"])
        if ty == "float":
            return f"sum(({self.expr('float', inner, 1)} for {c} in {items}{clause}), {self.expr('float', scope, 0)})"
        item = ty[5:-1]
        if ty in ("list[D]", "list[int]", "list[float]") and r.random() < 0.4:
            of = self.expr(ty, scope, 0)
            return f"sorted({of}, key={self.without_sets(lambda: self.key(item, scope))})"
        if of == item and r.random() < 0.5:
            return f"list({items})"
        if r.random() < 0.3 and "|" not in item:
            # Two loops, and the second one may depend on the first.
            c2 = self.new_name("c")
            more, of2 = self.source(inner)
            return f"[{self.expr(item, inner | {c2: of2}, 1)} for {c} in {items}{clause} for {c2} in {more}][:9]"
        return f"[{self.expr(item, inner, 1)} for {c} in {items}{clause}]"

    def new(self, ty: str, scope: dict[str, str], depth: int, e) -> str:
        r = self.r
        if ty == "str":
            if depth <= 0:
                return repr(r.choice(["", "a", "bc", "é!", " x ", "100"]))
            return r.choice([
                lambda: f"str({e(r.choice(TYPES))})",
                lambda: f"({e('str')} + {e('str')})[:20]",
                lambda: f"f\"{{{e(r.choice(TYPES))}}}|{{{e('str')}}}\"[:30]",
                lambda: f"{e('str')}.{r.choice(['upper', 'strip', 'title'])}()",
                lambda: f"{e('str')}[::-1]",
                lambda: f"({e('str')} if {self.condition(scope, depth - 1)} else {e('str')})",
                lambda: repr(r.choice(["", "a", "bc"])),
            ])()
        if ty in CALLABLES:
            return self.callable(ty, scope, depth)
        if ty == "F1 | None":
            return "None" if r.random() < 0.3 else self.callable("F1", scope, depth)
        if ty.startswith("fs["):
            return f"[{', '.join(self.callable(ty[3:-1], scope, depth) for _ in range(r.randint(1, 3)))}]"
        if ty == "H":
            return f"H({self.callable('F1', scope, depth)}, {e('int')})"
        return super().new(ty, scope, depth, e)

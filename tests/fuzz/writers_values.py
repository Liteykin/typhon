"""A writer of random typed programs that keep ranges, slices, complex numbers and views of bytes."""

from writers import FunctionWriter

IMPORTS = """\
import cmath


def at(xs: list[int], by: slice) -> list[int]:
    return xs[by]


def backwards(r: range) -> range:
    return r[::-1]


def turned(z: complex, by: int) -> complex:
    return z * 1j + by


def flip(view: memoryview, by: int) -> None:
    for place in range(len(view)):
        view[place] ^= by & 255


"""
KEPT = ("range", "slice", "complex", "memoryview")


class ValueWriter(FunctionWriter):
    def program(self) -> str:
        return IMPORTS + super().program()

    def shown(self, value: str, ty: str, scope: dict[str, str] | None = None) -> str:
        if ty == "memoryview":
            return f"{value}.tobytes()"
        return value if ty in KEPT else super().shown(value, ty, scope)

    def small(self) -> str:
        return str(self.r.choice([-7, -3, -2, -1, 0, 1, 2, 3, 5, 9]))

    def set(self, name: str, ty: str, scope: dict[str, str], pad: str, depth: int) -> None:
        if ty not in KEPT:
            return super().set(name, ty, scope, pad, depth)
        self.lines.append(f"{pad}{name}{'' if name in scope else f': {ty}'} = {self.kept(ty, scope)}")
        self.declared[name] = scope[name] = ty

    def expr(self, ty: str, scope: dict[str, str], depth: int) -> str:
        r = self.r
        if ty in KEPT:
            return self.kept(ty, scope)
        names = [name for name, kept in scope.items() if kept in KEPT]
        if ty not in ("int", "bool", "list[int]") or depth <= 0 or not names or r.random() < 0.7:
            return super().expr(ty, scope, depth)
        name = r.choice(names)
        e = lambda: super(ValueWriter, self).expr("int", scope, depth - 1)
        ways = {
            ("range", "int"): ["len({n})", "{n}.start", "{n}.stop", "{n}.step", "{n}.count({e})", "sum({n}[:9])"],
            ("range", "bool"): ["({e} in {n})", "({n} == range({s}, {s}))", "bool({n})"],
            ("range", "list[int]"): ["list({n}[:9])", "[*{n}[-5:]]", "[x * 2 for x in {n}[:5]]"],
            ("slice", "int"): ["{n}.indices(9)[{i}]", "len([1, 2, 3, 4][{n}])"],
            ("slice", "bool"): ["({n} == slice({s}, {s}))", "({n}.start is None)"],
            ("slice", "list[int]"): ["at([{e}, 2, 3, 4], {n})", "[5, 6, 7, 8, 9][{n}]"],
            ("complex", "int"): ["int({n}.real % 1000)", "hash({n})"],
            ("complex", "bool"): ["({n} == {e})", "bool({n})", "cmath.isfinite({n})"],
            ("memoryview", "int"): ["len({n})", "{n}.nbytes", "sum({n})", "{n}.count({e} & 255)"],
            ("memoryview", "bool"): ["({n} == b'abc')", "({e} in {n})", "{n}.c_contiguous"],
            ("memoryview", "list[int]"): ["{n}.tolist()", "list({n}[1:])", "sorted({n}[::-2])"],
        }.get((scope[name], ty))
        if not ways:
            return super().expr(ty, scope, depth)
        way = r.choice(ways).replace("{n}", name).replace("{i}", str(r.randint(0, 2)))
        while "{s}" in way:
            way = way.replace("{s}", self.small(), 1)
        return way.replace("{e}", e()) if "{e}" in way else way

    def kept(self, ty: str, scope: dict[str, str]) -> str:
        """A new value of one of the types."""
        r, s = self.r, self.small
        names = [name for name, kept in scope.items() if kept == ty]
        e = lambda: super(ValueWriter, self).expr("int", scope, 1)
        bound = lambda: r.choice([s(), s(), "None"])
        part = lambda n: f"{n}[{r.choice(['', s()])}:{r.choice(['', s()])}{step()}]"
        step = lambda: r.choice(["", "", ":2", ":-1", ":-2", ":3"])
        number = lambda: r.choice(["1.5", "-2.0", "0.0", "3", "0.1", "-7", "1e9"])
        new = {
            "range": [
                lambda: f"range({s()})",
                lambda: f"range({s()}, {s()})",
                lambda: f"range({e()} % 50, {s()}, {r.choice([-3, -2, -1, 1, 2, 4])})",
            ],
            "slice": [
                lambda: f"slice({bound()})",
                lambda: f"slice({bound()}, {bound()}, {r.choice(['None', '1', '2', '-1', '-3'])})",
            ],
            "complex": [
                lambda: f"complex({number()}, {number()})",
                lambda: f"({number()} + {r.choice(['2j', '0.5j', '-1j', '1e3j'])})",
                lambda: f"turned({number()} + 1j, {e()} % 100)",
            ],
            "memoryview": [
                lambda: f"memoryview(bytearray([{e()} & 255, 2, 3, 97]))",
                lambda: f"memoryview(bytearray(b{r.choice(['abc', 'hello world', '', 'xyzxyz'])!r}))",
                lambda: "memoryview(b'fixed')",
            ],
        }[ty]
        if names and r.random() < 0.6:
            n, m = r.choice(names), r.choice(names)
            new = {
                "range": [lambda: part(n), lambda: f"backwards({n})"],
                "slice": [lambda: f"slice({n}.start, {n}.stop, {r.choice([-2, 2])})"],
                "complex": [
                    lambda: f"({n} {r.choice('+-*')} {m})",
                    lambda: f"({n} {r.choice('+-*/')} {number()})",
                    lambda: f"({number()} {r.choice('+-*/')} {n})",
                    lambda: f"turned({n}, 2)",
                    lambda: f"{r.choice(['-', '+'])}{n}",
                    lambda: f"{n}.conjugate()",
                    lambda: f"({n} / {m})",
                ],
                "memoryview": [lambda: part(n), lambda: f"{n}.toreadonly()"],
            }[ty]
        return r.choice(new)()

    def statement(self, scope: dict[str, str], depth: int, loop: bool, returns: str | None, nest: int) -> None:
        r, pad = self.r, "    " * depth
        kind = r.random()
        if kind < 0.12:
            return self.set(self.new_name(), r.choice(KEPT), scope, pad, 1)
        names = [name for name in self.mine(scope, depth, returns) if scope[name] in KEPT]
        if kind < 0.35 and names:
            return self.lines.extend(pad + line for line in self.use(r.choice(names), scope))
        super().statement(scope, depth, loop, returns, nest)

    def use(self, name: str, scope: dict[str, str]) -> list[str]:
        r, s = self.r, self.small
        e = lambda: super(ValueWriter, self).expr("int", scope, 1)
        ways = {
            "range": [
                lambda: [f"print({name}, len({name}), {name}[:{s()}], {name} == {self.kept('range', scope)})"],
                lambda: [f"print({name}[{s()}])"],
                lambda: [f"for x in {name}[:4]:", f"    print(x, {name}.index(x), x in {name})"],
                lambda: [f"print(hash({name}) == hash({name}[:]), {name}.count({s()}), max({name}, default={s()}))"],
            ],
            "slice": [
                lambda: [f"print({name}, {name} == {self.kept('slice', scope)}, {name}.indices({r.randint(0, 9)}))"],
                lambda: [f"print('abcdef'[{name}], b'abcdef'[{name}], (1, 2, 3)[{name}], [*range(9)][{name}])"],
                lambda: [f"print({name}.start, {name}.stop, {name}.step, at([1, 2, 3], {name}))"],
            ],
            "complex": [
                lambda: [f"print({name}, {name}.real, {name}.imag, {name} == {self.kept('complex', scope)})"],
                lambda: [f"print(f'{{{name}:.3f}}', str({name}), {name} != {name}.conjugate(), bool({name}))"],
                lambda: [f"print(abs({name}) >= 0, cmath.isnan({name}), {name} ** 2 if {name} else 0)"],
                lambda: [f"{name} {r.choice('+-*')}= {r.choice(['2', '1.5', '1j', name])}", f"print({name})"],
            ],
            "memoryview": [
                lambda: [f"{name}[{s()}] = {e()} % {r.choice([256, 256, 300])}", f"print({name}.tolist())"],
                lambda: [f"flip({name}[{s()}:], {e()})", f"print(bytes({name}))"],
                lambda: [f"{name}[1:3] = b{r.choice(['ab', 'ab', 'abc'])!r}", f"print({name}.hex())"],
                lambda: [f"print({name}.shape, {name}.strides, {name}.readonly, {name}.contiguous, {name}.nbytes)"],
                lambda: [f"print({name} == {self.kept('memoryview', scope)}, bytearray({name}), {name}[{s()}])"],
                lambda: [f"print({name}.cast('b').tolist())"],
                lambda: [f"{name}[:] = {name}[::-1]", f"print({name}.tobytes())"],
            ],
        }[scope[name]]
        return r.choice(ways)()

"""Writes data classes with all kinds of attributes, and uses them on Typhon and on CPython.

    python3 tests/fuzz/fuzz_data.py <programs> [first seed] [--build]

Only an attribute with a type is a field: `total = 0` and `total: ClassVar[int] = 0` aren't,
whatever an object does with them. Printing, comparing, hashing, `asdict`, `replace` and `match`
have to agree about that, also for derived classes. The programs also have generators that only
yield `None`.
"""

import random

from fuzz_views import main

START = '''import sys
from collections.abc import Iterator
from dataclasses import asdict, astuple, dataclass, field, replace
from typing import ClassVar


def pause(times: int) -> Iterator[None]:
    for i in range(times):
        yield


n = len(sys.argv)
'''
VALUES = {
    "int": ["n", "3", "n + 4", "-1", "0"],
    "float": ["0.5", "n / 4", "-2.0"],
    "str": ["'a'", "str(n)", "'é'", "''"],
    "bool": ["True", "n > 3"],
    "int | None": ["None", "n", "7"],
    "str | None": ["None", "'b'"],
    "tuple[int, str]": ["(n, 'x')", "(2, '')"],
    "list[int]": ["[]", "[n, 2]", "list(range(n))"],
}


class Class:
    def __init__(self, name: str) -> None:
        self.name = name
        self.options: list[str] = []
        self.is_frozen = self.is_ordered = False
        self.has_base = False
        # The name and the type of each field, and whether it has a default or is keyword-only.
        self.fields: list[tuple[str, str, bool, bool]] = []
        # The attributes that aren't fields, each with a value of its type.
        self.beside: list[tuple[str, str]] = []


class Writer:
    def __init__(self, seed: int) -> None:
        self.r = random.Random(seed)
        self.lines: list[str] = []
        self.classes: list[Class] = []

    def value(self, ty: str) -> str:
        known = next((known for known in self.classes if known.name == ty), None)
        return self.new(known) if known else self.r.choice(VALUES[ty])

    def new(self, of: Class) -> str:
        args, by_name = [], False
        for name, ty, has_default, only_by_name in of.fields:
            if has_default and self.r.random() < 0.4:
                by_name = True
                continue
            by_name |= only_by_name or self.r.random() < 0.15
            args.append(f"{name}={self.value(ty)}" if by_name else self.value(ty))
        # Keyword arguments come last.
        args.sort(key=lambda arg: arg.split("=")[0].isidentifier() and "=" in arg)
        return f"{of.name}({', '.join(args)})"

    def class_(self, number: int) -> None:
        r, new = self.r, Class(f"C{number}")
        base = r.choice(self.classes) if self.classes and r.random() < 0.3 else None
        if base:
            new.fields, new.beside = base.fields[:], base.beside[:]
            new.has_base = base.has_base = True
            new.is_frozen = base.is_frozen
        else:
            new.is_frozen = r.random() < 0.3
        new.is_ordered = r.random() < 0.3
        options = [f"{name}=True" for name, is_on in (("frozen", new.is_frozen), ("order", new.is_ordered)) if is_on]
        if not new.is_ordered and r.random() < 0.1:
            options.append("eq=False")
        self.lines += ["", f"@dataclass({', '.join(options)})" if options else "@dataclass"]
        self.lines.append(f"class {new.name}({base.name}):" if base else f"class {new.name}:")
        types = [*VALUES, *[known.name for known in self.classes]]
        has_default = any(field[2] and not field[3] for field in new.fields)
        for place in range(r.randint(0 if base else 1, 5)):
            name, kind = f"a{number}{place}", r.random()
            if kind < 0.2:
                ty = r.choice(["int", "float", "str", "bool"])
                self.lines.append(f"    {name} = {VALUES[ty][0] if ty != 'bool' else 'True'}".replace("= n", "= 1"))
                new.beside.append((name, ty))
            elif kind < 0.4:
                ty = r.choice(["int", "float", "str", "int | None"])
                self.lines.append(f"    {name}: ClassVar[{ty}] = {VALUES[ty][0]}".replace("= n", "= 1"))
                new.beside.append((name, ty))
            else:
                ty = r.choice(types)
                only_by_name = r.random() < 0.1
                gets_one = (has_default and not only_by_name) or r.random() < 0.3
                text = f"    {name}: {ty}"
                value = None if ty not in VALUES or ty == "list[int]" else r.choice(
                    [v for v in VALUES[ty] if "n" not in v] or ["(2, 'x')"]
                )
                if gets_one and value is None and ty != "list[int]":
                    continue
                parts = ["default_factory=list" if ty == "list[int]" else f"default={value}"] if gets_one else []
                parts += ["kw_only=True"] if only_by_name else []
                if parts and (only_by_name or ty == "list[int]" or r.random() < 0.1):
                    text += f" = field({', '.join(parts)})"
                elif gets_one:
                    text += f" = {value}"
                self.lines.append(text)
                new.fields.append((name, ty, gets_one, only_by_name))
                has_default |= gets_one and not only_by_name
        self.lines.append("")
        self.classes.append(new)
        sets = [] if new.is_frozen else [f"self.{name} = {self.value(ty)}" for name, ty in new.beside]
        if r.random() < 0.4:
            body = r.sample(sets, min(len(sets), 1)) if r.random() < 0.6 else []
            self.lines += [
                "    def __post_init__(self) -> None:", *["        " + line for line in body or ["print('made')"]], ""
            ]
        if sets and r.random() < 0.6:
            self.lines += ["    def set(self) -> None:", "        " + r.choice(sets), ""]
            new.options.append("set")
        self.lines += [
            "    def tell(self) -> str:",
            f"        return f'{{self}}{''.join(f'|{{self.{name}}}' for name, _ in new.beside)}'",
            "",
        ]

    def use(self, number: int) -> None:
        r, of = self.r, self.r.choice(self.classes)
        a, b = f"x{number}", f"y{number}"
        self.lines += [f"{a} = {self.new(of)}", f"{b} = {self.new(of)}"]
        for _ in range(r.randint(1, 5)):
            ways = [
                f"print({a})",
                f"print({a} == {b}, {a} != {b}, {a} == {a})",
                f"print({a}.tell())",
                f"print([{a}, {b}], ({a}, 1))",
            ]
            if of.is_ordered:
                ways += [f"print({a} < {b} if {a} != {b} else {a} <= {b})", f"print(max({a}, {b}), sorted([{a}, {b}]))"]
            if of.is_frozen:
                ways += [f"print(len({{{a}, {b}}}), {{{a}: 1}})", f"print(hash({a}) == hash({b}) or {a} != {b})"]
            elif of.beside:
                name, ty = r.choice(of.beside)
                ways += [f"{a}.{name} = {self.value(ty)}"] * 2
            if "set" in of.options:
                ways += [f"{a}.set()"] * 2
            if of.fields:
                name, ty = r.choice(of.fields)[:2]
                if not of.has_base:
                    ways.append(f"print(replace({a}, {name}={self.value(ty)}).tell())")
                if not of.is_frozen:
                    ways.append(f"{a}.{name} = {self.value(ty)}")
            by_place = [field[0] for field in of.fields if not field[3]]
            names = ", ".join(f"p{i}" for i in range(len(by_place)))
            ways.append(f"match {a}:\n    case {of.name}({names}):\n        print({names or '0'})")
            if not of.has_base:
                ways += [f"print(asdict({a}))", f"print(astuple({a}))"]
            way = r.choice(ways)
            if "<" in way or "sorted" in way:
                way = f"try:\n    {way}\nexcept TypeError as error:\n    print('no order')"
            self.lines.append(way)

    def pauses(self, number: int) -> None:
        r = self.r
        ty = r.choice(["int | None", "str | None", "float | None", "int | str | None"])
        self.lines += r.choice(
            [
                [f"z{number}: {ty}", f"for z{number} in pause(n + 1):", f"    print(z{number}, z{number} is None)"],
                [f"for i, z in enumerate(pause(2)):", "    print(i, z)"],
                ["print(list(pause(n)), tuple(pause(2)), set(pause(n)), [w for w in pause(3)])"],
                [f"l{number}: list[{ty}] = [w for w in pause(n)]", f"print(l{number}, None in l{number})"],
                [
                    f"m{number}: list[{ty}] = list(pause(2))",
                    f"m{number}.append({r.choice(['None', 'None'])})",
                    f"print(m{number})",
                ],
                ["print(next(pause(1)), [v for v in zip([1, 2, 3], pause(2))], dict(enumerate(pause(n))))"],
            ]
        )

    def program(self) -> str:
        r = self.r
        for number in range(r.choice([1, 1, 2, 3])):
            self.class_(number)
        self.lines.append("")
        for number in range(r.randint(1, 4)):
            self.use(number)
        if r.random() < 0.3:
            self.pauses(9)
        return START + "\n" + "\n".join(self.lines) + "\n"


if __name__ == "__main__":
    main(Writer)

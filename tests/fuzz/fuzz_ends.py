"""Writes programs that print when each of their objects ends, and runs them on Typhon and on CPython.

    python3 tests/fuzz/fuzz_ends.py <programs> [first seed] [--build]

Objects with a `__del__` go into variables, lists, dictionaries, tuples, attributes and generators,
and come out of them in every way that there is. No object holds itself, because nothing says when
such a circle ends. Each `__del__` also makes an int, often a large one, and the code around it goes on with
ints that need more than 64 bits. The programs also have classes with several bases, whose methods call each other
through `super()` and `super(Class, self)`.
"""

import random

from fuzz_views import main

START = '''import sys
from collections.abc import Iterator


class End:
    def __init__(self, name: str) -> None:
        self.name = name

    def __del__(self) -> None:
        print("end", self.name)
        made.append(made[-1] * GROWTH % LIMIT + 1)


class Holder(End):
    def __init__(self, name: str, one: End | None, two: End | None) -> None:
        super().__init__(name)
        self.one = one
        self.two = two


def give(end: End, times: int) -> Iterator[End]:
    try:
        for turn in range(times):
            yield end
            yield End(f"{end.name}-{turn}")
    finally:
        print("last of", end.name)


def holds(x: End | None, y: End) -> bool:
    return x is y or isinstance(x, Holder) and (holds(x.one, y) or holds(x.two, y))


def unless_circle(x: End, owner: Holder) -> End | None:
    return None if holds(x, owner) else x


def show(xs: list[End]) -> str:
    return " ".join([x.name for x in xs])


n = len(sys.argv)
made = [1]
LIMIT = 2**150
'''


class Writer:
    def __init__(self, seed: int):
        self.r = random.Random(seed)
        self.lines: list[str] = []
        self.count = 0
        self.functions: list[tuple[str, list[str], str]] = []

    def name(self, start: str) -> str:
        self.count += 1
        return f"{start}{self.count}"

    def end(self, scope: dict[str, str], depth: int = 0) -> str:
        """An object: one that a variable has, or a new one."""
        r = self.r
        kept = [name for name, ty in scope.items() if ty in ("End", "Holder")]
        if kept and r.random() < 0.45:
            return r.choice(kept)
        if depth < 2 and r.random() < 0.25:
            return self.holder(scope, depth)
        calls = [found for found in self.functions if found[2] == "End"]
        if calls and depth < 2 and r.random() < 0.2:
            return self.call(r.choice(calls), scope, depth + 1)
        return f'End("{self.name("e")}")'

    def holder(self, scope: dict[str, str], depth: int) -> str:
        one, two = (self.r.choice(["None", self.end(scope, depth + 1)]) for _ in range(2))
        return f'Holder("{self.name("h")}", {one}, {two})'

    def call(self, function: tuple[str, list[str], str], scope: dict[str, str], depth: int) -> str:
        name, params, _ = function
        return f"{name}({', '.join(self.value(ty, scope, depth) for ty in params)})"

    def value(self, ty: str, scope: dict[str, str], depth: int = 0) -> str:
        r = self.r
        kept = [name for name, found in scope.items() if found == ty]
        if ty == "End":
            return self.end(scope, depth)
        if ty == "Holder":
            return self.holder(scope, depth)
        if ty == "int":
            lengths = [f"len({name})" for name, found in scope.items() if found in ("list[End]", "dict[int, End]")]
            return r.choice([str(r.randint(-3, 3)), "made[-1]", "made[-1]", "made[0] - made[-1]", *lengths, *kept])
        if ty == "Iterator[End]":
            return f"give({self.end(scope, depth + 1)}, {r.randint(0, 2)})"
        if kept and r.random() < 0.4:
            return r.choice(kept)
        ends = [self.end(scope, depth + 1) for _ in range(r.randint(0, 3))]
        match ty:
            case "list[End]":
                ways = [f"[{', '.join(ends)}]"] * 3 + [f"list({self.value('Iterator[End]', scope, depth + 1)})"]
                for xs in kept:
                    ways += [f"{xs}[::-1]", f"{xs}[1:]", f"{xs}[:]", f"{xs} + [{', '.join(ends)}]", f"{xs} * 2", f"[*{xs}]"]
                return r.choice(ways)
            case "dict[int, End]":
                pairs = ", ".join(f"{key}: {end}" for key, end in zip(r.sample(range(4), len(ends)), ends))
                return r.choice([f"{{{pairs}}}"] * 3 + [f"dict({d})" for d in kept] + [f"{{**{d}, {pairs}}}" for d in kept])
            case _:
                return f"({self.end(scope, depth + 1)}, {self.end(scope, depth + 1)})"

    def change(self, scope: dict[str, str]) -> list[str]:
        """Takes an object out of something, or puts one into it."""
        r = self.r
        name, ty = r.choice([*scope.items()])
        end = lambda: self.end(scope, 1)
        part = end()
        part = part if part.startswith("End(") else f"unless_circle({part}, {name})"
        key = r.randrange(4)
        match ty:
            case "End":
                ways = [[f"{name} = {end()}"], [f"print({name}.name)"], [f"print(({end()}).name, {name}.name)"]]
            case "Holder":
                ways = [
                    [f"{name}.one = {part}"], [f"{name}.two = None"], [f"{name}.one, {name}.two = {name}.two, {name}.one"],
                    [f"if {name}.one is not None:", f"    print({name}.one.name)"], [f"{name} = {self.holder(scope, 1)}"],
                ]
            case "list[End]":
                ways = [
                    [f"{name}.append({end()})"], [f"{name}.insert({key}, {end()})"], [f"{name}.extend({self.value(ty, scope)})"],
                    [f"if {name}:", f"    {name}.pop()"], [f"if {name}:", f"    print({name}.pop(0).name)"],
                    [f"if {name}:", f"    {name}[{r.choice([0, -1])}] = {end()}"], [f"if {name}:", f"    del {name}[{r.choice([0, -1])}]"],
                    [f"{name}[{r.choice(['1:', ':1', ':', '1:2'])}] = {self.value(ty, scope)}"],
                    [f"del {name}[{r.choice(['1:', ':1', ':', '::2', '::-2', '1::2'])}]"],
                    [f"{name}.clear()"], [f"{name}.reverse()"], [f"{name}.sort(key=lambda x: x.name)"], [f"{name} += {self.value(ty, scope)}"],
                    [f"{name}[:] = [x for x in {name} if x.name > 'e5']"], [f"{name} = {self.value(ty, scope)}"],
                    [f"if len({name}) < 9:", f"    {name} *= {r.choice([0, 1, 2])}"],
                    [f"if {name}:", f"    first, *rest = {name}", "    print(first.name, show(rest))", "    del first, rest"],
                    [f"for x in {name}:", "    print(x.name)", *r.choice([[], ["    break"]]), f"if {name}:", "    del x"],
                    [f"print(show({name}))"],
                ]
            case "dict[int, End]":
                ways = [
                    [f"{name}[{key}] = {end()}"], [f"{name}.pop({key}, None)"], [f"if {key} in {name}:", f"    del {name}[{key}]"],
                    [f"if {name}:", f"    print({name}.popitem()[1].name)"], [f"{name}.setdefault({key}, {end()})"],
                    [f"{name}.update({self.value(ty, scope)})"], [f"{name} |= {self.value(ty, scope)}"], [f"{name} = {self.value(ty, scope)}"],
                    [f"print(show(list({name}.values())), [*{name}])"],
                ]
            case "int":
                ways = [
                    [f"{name} += made[-1]"], [f"{name} += made[-1]"], [f"{name} = {name} * made[-1] % LIMIT"], [f"print({name})"],
                    [f"print({name}, made[-1], {name} < made[-1])"], [f"made.append({name})"], ["del made[1:]"],
                    [f"made[0] = {name}"], [f"{name} = {self.value(ty, scope)}"], [f"{name} = sum(made) % LIMIT"],
                ]
            case "tuple[End, End]":
                left, right = self.name("p"), self.name("p")
                ways = [
                    [f"{left}, {right} = {name}", f"print({left}.name, {right}.name)", f"del {left}, {right}"],
                    [f"{name} = {self.value(ty, scope)}"], [f"{name} = {name}[::-1]"], [f"print({name}[1].name)"],
                ]
            case _:
                ways = [
                    [f"for x in {name}:", "    print(x.name)", "    break"], [f"{name} = {self.value(ty, scope)}"],
                    [f"print(show(list({name})))"], [f"print(sum(1 for _ in {name}))"],
                ]
        return r.choice(ways)

    def block(self, scope: dict[str, str], depth: int, size: int) -> list[str]:
        r, lines = self.r, []
        # What one part of an `if` deletes would be missing after it.
        outside = {*scope} if depth else set()
        for _ in range(size):
            kind = r.random()
            if kind < 0.3 or not scope:
                ty = r.choice(TYPES)
                name = self.name("v")
                lines.append(f"{name}: {ty} = {self.value(ty, scope)}")
                scope[name] = ty
            elif kind < 0.4 and (names := [name for name in scope if name not in outside]):
                lines.append(f"del {(name := r.choice(names))}")
                del scope[name]
            elif kind < 0.5 and self.functions:
                lines.append(self.call(r.choice(self.functions), scope, 0))
            elif kind < 0.65 and depth < 2:
                inner = lambda: ["    " + line for line in self.block({**scope}, depth + 1, r.randint(1, 3))]
                ways = [
                    lambda: [f"if n == {r.randint(1, 2)}:", *inner(), "else:", *inner()],
                    lambda: [f"for turn in range({r.randint(1, 2)}):", *inner()],
                    lambda: ["try:", *inner(), "    raise ValueError(n)", *self.handler(inner)],
                    lambda: ["try:", *inner(), "finally:", '    print("finally")', *inner()],
                ]
                lines += r.choice(ways)()
            else:
                lines += self.change(scope)
            lines.append(f'print("-- {self.name("")}"{r.choice(["", ", made[-1]"])})')
        return lines

    def handler(self, inner: Callable[[], list[str]]) -> list[str]:
        error = self.name("error")
        return [f"except ValueError as {error}:", *inner(), f"    print({error})"]

    def function(self, number: int) -> None:
        r = self.r
        params = [r.choice(TYPES) for _ in range(r.randint(0, 3))]
        returns = r.choice(["End", "End", "list[End]", "None"])
        scope = {f"a{number}{place}": ty for place, ty in enumerate(params)}
        written = ", ".join(f"{name}: {ty}" for name, ty in scope.items())
        body = self.block(scope, 0, r.randint(1, 5))
        if returns != "None":
            body.append(f"return {self.value(returns, scope)}")
        self.lines += ["", "", f"def f{number}({written}) -> {returns}:", *("    " + line for line in body)]
        self.functions.append((f"f{number}", params, returns))

    def classes(self) -> list[str]:
        """Classes with several bases, and a line that asks each of them who it is."""
        r = self.r
        real = {"Root": type("Root", (), {})}
        lines = ["", "", "class Root:", "    def who(self) -> str:", '        return "Root"']
        for number in range(r.randint(2, 6)):
            name = f"C{number}"
            bases = r.sample([*real], min(len(real), r.choice([1, 1, 2, 2, 3])))
            try:
                real[name] = type(name, tuple(real[base] for base in bases), {})
            except TypeError:
                # There is no order for these bases.
                bases = [r.choice([*real])]
                real[name] = type(name, (real[bases[0]],), {})
            lines += ["", "", f"class {name}({', '.join(bases)}):"]
            above = [found.__name__ for found in real[name].__mro__[:-2]]
            start = r.choice(["super()", f"super({name}, self)", f"super({r.choice(above)}, self)"])
            method = ["    def who(self) -> str:", f'        return "{name}>" + {start}.who()']
            lines += method if r.random() < 0.8 else ["    pass"]
        lines += ["", "", "def ask(root: Root) -> str:", "    return root.who()", "", ""]
        return lines + [f"print({name}().who(), ask({name}()))" for name in real]

    def program(self) -> str:
        r = self.r
        classes = self.classes() if r.random() < 0.3 else []
        for number in range(r.randint(1, 4)):
            self.function(number)
        self.lines += classes or ["", ""]
        self.lines += self.block({}, 0, r.randint(3, 8))
        growth = r.choice(["3", "1000003", "2**40", "2**50", "-(2**62)"])
        return f"{START}GROWTH = {growth}\n" + "\n".join(self.lines) + "\n"


TYPES = ["int", "int", "End", "Holder", "list[End]", "list[End]", "dict[int, End]", "tuple[End, End]", "Iterator[End]"]

if __name__ == "__main__":
    main(Writer)

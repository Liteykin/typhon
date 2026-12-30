"""A writer of random typed programs that use `itertools`, `collections`, `heapq` and `functools`."""

from writers import FunctionWriter

IMPORTS = """\
from bisect import bisect_left, bisect_right, insort
from collections import Counter, OrderedDict, defaultdict, deque
from functools import partial, reduce
from heapq import heapify, heappop, heappush, heappushpop, heapreplace, merge, nlargest, nsmallest
from itertools import accumulate, batched, chain, combinations, compress, count, cycle, dropwhile, filterfalse
from itertools import groupby, islice, pairwise, permutations, product, repeat, starmap, takewhile, zip_longest


def mixed(a: int, b: int) -> int:
    return a ^ b * 3


def doubled(a: int) -> int:
    print("doubled", a)
    return a * 2


def is_odd(a: int) -> bool:
    return a % 2 == 1


"""
KEPT = {
    "Q": "deque[int]",
    "C": "Counter[int]",
    "M": "defaultdict[int, list[int]]",
    "K": "defaultdict[str, int]",
    "O": "OrderedDict[int, int]",
}


class LibraryWriter(FunctionWriter):
    # Whether the code is for a function that a call of the library gets, which stays short.
    is_plain = False

    def program(self) -> str:
        return IMPORTS + super().program()

    def shown(self, value: str, ty: str, scope: dict[str, str] | None = None) -> str:
        return value if ty in KEPT else super().shown(value, ty, scope)

    def closed(self, scope: dict[str, str], *, is_lambda: bool = False) -> dict[str, str]:
        # A function that changes one of these during a loop over it would end most programs.
        return {n: t for n, t in super().closed(scope, is_lambda=is_lambda).items() if t not in KEPT}

    def plain(self, count: int, returns: str, scope: dict[str, str]) -> str:
        """A function for ints without defaults, whose types only follow from its context."""
        if self.r.random() < 0.3:
            return "is_odd" if returns == "bool" else ["doubled", "mixed"][count - 1]
        names = [self.new_name("a") for _ in range(count)]
        self.declared |= {name: "int" for name in names}
        inner = self.closed(scope, is_lambda=True) | {name: "int" for name in names}
        before, self.is_plain = self.is_plain, True
        body = self.without_sets(lambda: self.expr(returns, inner, 2))
        self.is_plain = before
        return f"lambda {', '.join(names)}: {body}"

    def set(self, name: str, ty: str, scope: dict[str, str], pad: str, depth: int) -> None:
        if ty not in KEPT:
            return super().set(name, ty, scope, pad, depth)
        self.lines.append(f"{pad}{name}{'' if name in scope else f': {KEPT[ty]}'} = {self.expr(ty, scope, 1)}")
        self.declared[name] = scope[name] = ty

    def ints(self, scope: dict[str, str], depth: int) -> str:
        """A short list of ints, or something else with a length."""
        r = self.r
        names = [n for n, t in scope.items() if t == "list[int]"]
        if names and r.random() < 0.5:
            return f"{r.choice(names)}[:5]"
        return f"[{', '.join(self.expr('int', scope, min(depth, 1)) for _ in range(r.choice([0, 1, 2, 3, 3, 4])))}]"

    def items(self, scope: dict[str, str], depth: int) -> str:
        # The iterable of a comprehension can't have a `:=`.
        return self.without_sets(lambda: self.items_of(scope, depth))

    def items_of(self, scope: dict[str, str], depth: int, is_iterator: bool = False) -> str:
        """Any iterable with a few ints."""
        r = self.r
        some = lambda: self.ints(scope, depth)
        if depth <= 0:
            return some()
        more = lambda: self.items(scope, depth - 1)
        e = lambda: self.expr("int", scope, depth - 1)
        small = lambda: r.randint(0, 4)
        a, b = self.new_name("c"), self.new_name("c")
        kept = [f"{n}{'.values()' if t == 'O' else ''}" for n, t in scope.items() if t in ("Q", "O")]
        ways = [
            lambda: f"chain({more()}, {more()})",
            lambda: f"chain({some()}, {more()}, {some()})",
            lambda: f"chain.from_iterable([{some()}, {some()}])",
            lambda: f"islice({more()}, {small()})",
            lambda: f"islice({more()}, {small()}, {r.choice(['None', '4', '7'])}, {r.randint(1, 3)})",
            lambda: f"takewhile({self.plain(1, 'bool', scope)}, {more()})",
            lambda: f"dropwhile({self.plain(1, 'bool', scope)}, {more()})",
            lambda: f"filterfalse({r.choice([lambda: 'None', lambda: self.plain(1, 'bool', scope)])()}, {more()})",
            lambda: f"compress({more()}, [{', '.join(self.expr('bool', scope, 0) for _ in range(3))}])",
            lambda: f"accumulate({more()})",
            lambda: f"accumulate({more()}, {self.plain(2, 'int', scope)})",
            lambda: f"accumulate({more()}, initial={e()})",
            lambda: f"starmap({self.plain(2, 'int', scope)}, zip({some()}, {some()}))",
            lambda: f"map({self.plain(1, 'int', scope)}, {more()})",
            lambda: f"filter({self.plain(1, 'bool', scope)}, {more()})",
            lambda: f"({a} - {b} for {a}, {b} in pairwise({more()}))",
            lambda: f"(sum({a}) for {a} in batched({more()}, {r.randint(1, 3)}))",
            lambda: f"({a} ^ {b} for {a}, {b} in product({some()}, {some()}))",
            lambda: f"({a} - {b} for {a}, {b} in {r.choice(['combinations', 'permutations'])}({some()}, 2))",
            lambda: f"({a} | {b} for {a}, {b} in zip_longest({some()}, {some()}, fillvalue={e()}))",
            lambda: f"({a} + len(list({b})) for {a}, {b} in groupby({some()}))",
            lambda: f"islice(count({e()}, {r.choice(['1', '2', '-3'])}), {small()})",
            lambda: f"islice(cycle({some()}), {small()})",
            lambda: f"repeat({e()}, {small()})",
            lambda: f"merge(sorted({some()}), sorted({some()}))",
            lambda: f"reversed({some()})",
        ]
        return r.choice(kept) if kept and not is_iterator and r.random() < 0.15 else r.choice(ways)()

    def expr(self, ty: str, scope: dict[str, str], depth: int) -> str:
        r = self.r
        if ty in KEPT:
            size = r.choice(["", "", ", 3", ", maxlen=2"])
            made = {"M": "defaultdict(list)", "K": "defaultdict(int)", "O": "OrderedDict()"}
            return made.get(ty) or (
                f"deque({self.ints(scope, 1)}{size})" if ty == "Q" else f"Counter({self.ints(scope, 1)})"
            )
        if ty not in ("int", "bool", "list[int]") or depth <= 0 or self.is_plain or r.random() < 0.8:
            return super().expr(ty, scope, depth)
        d = depth - 1
        some, items = lambda: self.ints(scope, d), lambda: self.items(scope, d)
        e = lambda t="int": self.expr(t, scope, d)
        if ty == "bool":
            return r.choice([lambda: f"any({items()})", lambda: f"all({items()})", lambda: f"({e()} in {some()})"])()
        if ty == "list[int]":
            by = lambda: r.choice(["", f", key={self.plain(1, 'int', scope)}"])
            return r.choice([
                lambda: f"list({items()})",
                lambda: f"sorted({items()}{by()})",
                lambda: f"{r.choice(['nsmallest', 'nlargest'])}({r.randint(0, 3)}, {some()}{by()})",
                lambda: f"[*{items()}]",
            ])()
        ways = [
            lambda: f"sum({items()}, {e()})",
            lambda: f"next({self.without_sets(lambda: self.items_of(scope, 1, True))}, {e()})" if r.random() < 0.7 else f"next(iter({some()}), {e()})",
            lambda: f"{r.choice(['min', 'max'])}({items()}, default={e()}, key={self.plain(1, 'int', scope)})",
            lambda: f"{r.choice(['min', 'max'])}({items()}, default={e()})",
            lambda: f"reduce({self.plain(2, 'int', scope)}, {some()}, {e()})",
            lambda: f"partial(mixed, {e()})({e()})",
            lambda: f"{r.choice(['bisect_left', 'bisect_right'])}(sorted({some()}), {e()})",
            lambda: f"len(list({items()}))",
        ]
        for name, kept in scope.items():
            if kept == "Q":
                ways += [
                    lambda n=name: f"({n}[{r.choice([0, -1])}] if {n} else {e()})", lambda n=name: f"{n}.count({e()})"
                ]
            if kept == "C":
                ways += [lambda n=name: f"{n}[{e()}]", lambda n=name: f"{n}.total()"]
            if kept == "K":
                ways.append(lambda n=name: f"{n}[{r.choice(['a', 'b'])!r}]")
            if kept == "O":
                ways.append(lambda n=name: f"{n}.get({e()}, {e()})")
        return r.choice(ways)()

    def statement(self, scope: dict[str, str], depth: int, loop: bool, returns: str | None, nest: int) -> None:
        r, pad = self.r, "    " * depth
        kind = r.random()
        if kind < 0.08:
            return self.keep(scope, pad)
        if kind < 0.25 and (names := [n for n in self.mine(scope, depth, returns) if scope[n] in KEPT]):
            return self.lines.extend(pad + line for line in self.change(r.choice(names), scope))
        if kind < 0.3:
            return self.heap(scope, pad)
        if kind < 0.38 and nest:
            one = self.new_name("i")
            self.lines.append(f"{pad}for {one} in {self.without_sets(lambda: self.items(scope, 2))}:")
            self.declared[one] = "int"
            there = {n: t for n, t in scope.items() if t not in KEPT}
            return self.block(there | {one: "int"}, depth + 1, True, returns, nest - 1)
        super().statement(scope, depth, loop, returns, nest)

    def keep(self, scope: dict[str, str], pad: str) -> None:
        self.set(self.new_name(), self.r.choice([*KEPT]), scope, pad, 1)

    def change(self, name: str, scope: dict[str, str]) -> list[str]:
        r = self.r
        e = lambda: self.without_sets(lambda: self.expr("int", scope, 1))
        some = lambda: self.without_sets(lambda: self.ints(scope, 1))
        shown = f"print({name}, len({name}))"
        pops = lambda *ways: [f"if {name}:", f"    print({name}.{r.choice(ways)})"] if r.random() < 0.95 else [
            f"print({name}.{r.choice(ways)})"
        ]
        ways = {
            "Q": [
                lambda: [f"{name}.{r.choice(['append', 'appendleft'])}({e()})", shown],
                lambda: [f"{name}.{r.choice(['extend', 'extendleft'])}({some()})", shown],
                lambda: pops("pop()", "popleft()"),
                lambda: [f"{name}.rotate({r.randint(-3, 3)})", shown],
                lambda: [f"{name}.reverse()", f"print({name}, {name} == deque({some()}), {e()} in {name})"],
            ],
            "C": [
                lambda: [f"{name}.{r.choice(['update', 'subtract'])}({some()})", shown],
                lambda: [
                    f"{name}[{e()}] += {r.randint(1, 3)}", f"print({name}.most_common({r.choice(['', '1', '2'])}))"
                ],
                lambda: [f"print({name} {r.choice('+-&|')} Counter({some()}))"],
                lambda: [f"print(sorted({name}.elements()), {name}.total())"],
            ],
            "M": [
                lambda: [f"{name}[{e()} % 3].append({e()})", shown],
                lambda: [f"{name}[{e()} % 3] += {some()}", f"print(sorted({name}.items()), {e()} in {name})"],
            ],
            "K": [
                lambda: [f"{name}[{r.choice('abc')!r}] {r.choice('+-^')}= {e()}", shown],
                lambda: [f"print({name}.pop({r.choice('abc')!r}, 0), {name})"],
            ],
            "O": [
                lambda: [f"{name}[{e()}] = {e()}", shown],
                lambda: pops("popitem()", "popitem(last=False)"),
                lambda: [f"if {name}:", f"    {name}.move_to_end(next(iter({name})))", f"print(list({name}.items()))"],
            ],
        }[scope[name]]
        return r.choice(ways)()

    def heap(self, scope: dict[str, str], pad: str) -> None:
        r, name = self.r, self.new_name("h")
        e = lambda: self.expr("int", scope, 1)
        lines = [f"{name}: list[int] = {self.ints(scope, 1)}", f"heapify({name})"]
        for _ in range(r.randint(1, 4)):
            lines += r.choice(
                [
                    lambda: [f"heappush({name}, {e()})"],
                    lambda: [f"print(heappushpop({name}, {e()}), {name})"],
                    lambda: [
                        f"if {name}:",
                        f"    print({r.choice([lambda: f'heappop({name})', lambda: f'heapreplace({name}, {e()})'])()}, {name})",
                    ],
                    lambda: [f"insort({name}, {e()})", f"heapify({name})", f"print({name})"],
                ]
            )()
        self.lines.extend(pad + line for line in lines)

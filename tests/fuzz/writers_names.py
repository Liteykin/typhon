"""A writer of random typed programs with enums and names for types."""

import re

from writers import LISTS, TYPES
from writers_shapes import GIVEN, SHAPES, ShapeWriter

IMPORTS = "from enum import Enum, IntEnum, StrEnum, auto\nfrom typing import NewType, TypeAlias\n"
ENUMS = '''\
class Color(Enum):
    RED = 1
    GREEN = 2
    BLUE = auto()
    ROSE = 1

    def after(self, steps: int) -> Color:
        every = list(Color)
        return every[(every.index(self) + steps) % len(every)]

    @property
    def warm(self) -> bool:
        return self is Color.RED

    @staticmethod
    def of(n: int) -> Color:
        return Color(n % 3 + 1)


class Level(IntEnum):
    NONE = 0
    LOW = 1
    MID = 5
    DEEP = -3
    TOP = auto()

    def least(self, other: Level) -> Level:
        return self if self < other else other


class Status(StrEnum):
    ON = auto()
    OFF = "off!"
    NONE = ""


class Way(Enum):
    NORTH = (0, 1)
    EAST = (1, 0)
    BOTH = (1, 1)

    @property
    def dx(self) -> int:
        return self.value[0]

    def turn(self) -> Way:
        match self:
            case Way.NORTH:
                return Way.EAST
            case Way.EAST | Way.BOTH:
                return Way((0, 1))

    def __str__(self) -> str:
        return self.name.lower()


@dataclass
class Tag:
    color: Color
    level: Level = Level.LOW
    way: Way | None = None

    def next(self) -> Tag:
        return Tag(self.color.after(1), self.level, self.way.turn() if self.way else Way.BOTH)


UserId = NewType("UserId", int)
'''
# More types by a short name, and the names that stand for a type.
ENUM_KINDS = {
    "E1": "Color",
    "E2": "Level",
    "E3": "Status",
    "E4": "Way",
    "I1": "UserId",
    "C1": "dict[Color, int]",
    "C2": "dict[Level, str]",
    "Q1": "set[Way]",
}
MEMBERS = {
    "E1": ["Color.RED", "Color.GREEN", "Color.BLUE"],
    "E2": ["Level.NONE", "Level.LOW", "Level.MID", "Level.DEEP", "Level.TOP"],
    "E3": ["Status.ON", "Status.OFF", "Status.NONE"],
    "E4": ["Way.NORTH", "Way.EAST", "Way.BOTH"],
}
NAMES = {
    "Ints": "list[int]",
    "Numbers": "dict[str, int]",
    "Row": "tuple[int, ...]",
    "MaybeD": "D | None",
    "MaybeWay": "Way | None",
    "Maker": "Callable[[int], int]",
    "Test": "Callable[[int], bool]",
    "Counts": "dict[Color, int]",
    "Colors": "list[Color]",
    "Whole": "int",
}
MORE_LISTS = ["list[E1]", "list[E2]", "list[E3]", "list[E4]", "list[Tag]", "list[E4 | None]"]


class NameWriter(ShapeWriter):
    attributes = ShapeWriter.attributes | {
        "E1": {"value": "int", "name": "str", "warm": "bool"},
        "E2": {"value": "int", "name": "str"},
        "E3": {"value": "str", "name": "str"},
        "E4": {"dx": "int", "name": "str"},
        "Tag": {"color": "E1", "level": "E2", "way": "E4 | None"},
    }
    methods = ShapeWriter.methods | {
        "E1": {"after": (["int"], "E1"), "of": (["int"], "E1")},
        "E2": {"least": (["E2"], "E2")},
        "E4": {"turn": ([], "E4")},
        "Tag": {"next": ([], "Tag")},
    }
    given = [*GIVEN, "E1", "E2", "E3", "E4", "Tag"]

    def program(self) -> str:
        r, code = self.r, super().program()
        before, _, rest = code.partition(SHAPES)
        first, later = [], []
        for name, ty in NAMES.items():
            way = r.choice(["type {} = {}", "{}: TypeAlias = {}", "{} = {}"])
            # A type can use a name that is defined after it.
            place = later if way[0] == "t" and r.random() < 0.3 else first
            place.append(way.format(name, ty) + "\n")
        if any(f"{n}(" in rest for n in ("Ints", "Colors", "Numbers")):
            first = [re.sub(r"^type (Ints|Colors|Numbers) ", r"\1 ", line) for line in first + later]
            later = []
        return IMPORTS + before + SHAPES + ENUMS + "".join(first) + "\n\n" + rest + "".join(later)

    def type(self) -> str:
        r = self.r
        if r.random() < 0.55:
            return super().type()
        return r.choice([*ENUM_KINDS, *MEMBERS, *MORE_LISTS, "Tag", "E1 | None", "E2 | None", "E4 | None", "E4 | None"])

    def written(self, ty: str) -> str:
        text = super().written(re.sub(r"\b[EICQ]\d\b", lambda found: ENUM_KINDS[found[0]], ty))
        for name, of in NAMES.items():
            if self.r.random() < 0.3:
                text = re.sub(rf"(?<![\w.]){re.escape(of)}(?!\w)", name, text)
        return text

    def shown(self, value: str, ty: str, scope: dict[str, str] | None = None) -> str:
        # In Python, the order of the members in a set is different in each run.
        if ty == "Q1":
            return f"sorted({value}, key=lambda way: way.value)"
        return value if ty in ENUM_KINDS or ty[0] == "E" or ty == "Tag" else super().shown(value, ty, scope)

    def set(self, name: str, ty: str, scope: dict[str, str], pad: str, depth: int) -> None:
        if ty not in ("C1", "C2", "Q1"):
            return super().set(name, ty, scope, pad, depth)
        is_new = self.declared.setdefault(name, ty) == ty and name not in scope and name not in self.foreign
        value = self.expr(ty, scope, depth)
        self.lines.append(f"{pad}{name}: {self.written(ty)} = {value}" if is_new else f"{pad}{name} = {value}")
        scope[name] = ty

    def statement(self, scope: dict[str, str], depth: int, loop: bool, returns: str | None, nest: int) -> None:
        r, pad = self.r, "    " * depth
        kind = r.random()
        e = lambda t: self.expr(t, scope, 2)
        if kind < 0.1 and nest:
            return self.every_member(scope, depth, loop, returns, nest)
        if kind < 0.14 and nest:
            ty, name = r.choice([*MEMBERS]), self.new_name("i")
            self.lines.append(f"{pad}for {name} in {r.choice([ENUM_KINDS[ty], f'reversed({ENUM_KINDS[ty]})'])}:")
            self.declared[name] = ty
            return self.block(scope | {name: ty}, depth + 1, True, returns, nest - 1)
        if kind < 0.2:
            names = [n for n in scope if scope[n] in ("C1", "C2", "Q1", "Tag")]
            if not names:
                return self.set(self.new_name(), r.choice(["C1", "C2", "Q1", "Tag"]), scope, pad, 2)
            return self.lines.append(pad + self.change_one(r.choice(names), scope))
        if kind < 0.24:
            ty = r.choice([*MEMBERS])
            spec = r.choice(["", ":>12", ":<9", "!r:>22", "!s", ":^11"])
            more = f"{{({e('E2')}):{r.choice(['d', '03d', 'x', '>5', ','])}}}"
            return self.lines.append(f"{pad}print(f\"{{({e(ty)}){spec}}}|{more}|\", {e(ty)}, [{e(ty)}])")
        if kind < 0.27:
            # A value that no member has raises an exception.
            names = r.choice(
                [("Color", e("int")), ("Status", e("str")), ("Level", e("int")), ("Way", f"({e('int')}, {e('int')})")]
            )
            self.lines.append(f"{pad}try:")
            self.lines.append(
                f"{pad}    print({names[0]}({names[1]}))" if r.random() < 0.6
                else f"{pad}    print({names[0]}[{e('str')}])"
            )
            self.lines.append(f"{pad}except (ValueError, KeyError) as error:")
            return self.lines.append(f"{pad}    print(type(error).__name__, error)")
        super().statement(scope, depth, loop, returns, nest)

    def change_one(self, name: str, scope: dict[str, str]) -> str:
        r, ty = self.r, scope[name]
        e = lambda t: self.expr(t, scope, 1)
        if ty == "Tag":
            part, of = r.choice([*self.attributes["Tag"].items()])
            return f"{name}.{part} = {e(of)}"
        if ty == "Q1":
            return r.choice([f"{name}.add({e('E4')})", f"{name}.discard({e('E4')})", f"{name}.update({e('list[E4]')})"])
        key, value = ("E1", "int") if ty == "C1" else ("E2", "str")
        return r.choice([
            f"{name}[{e(key)}] = {e(value)}",
            f"{name}.pop({e(key)}, {e(value)})",
            f"{name}.setdefault({e(key)}, {e(value)})",
            f"{name}.update({e(ty)})",
            f"{name}[{e(key)}] = {name}.get({e(key)}, {e(value)}){'[:9]' if value == 'str' else ' % 99'} + {self.constant('int') if value == 'int' else repr('+')}",
        ])

    def every_member(self, scope: dict[str, str], depth: int, loop: bool, returns: str | None, nest: int) -> None:
        """Branches for all members, without an `else`. What all of them set can be read later."""
        r, pad = self.r, "    " * depth
        ty = r.choice([*MEMBERS])
        names = [n for n, t in scope.items() if t == ty and n in self.mine(scope, self.level, None)]
        name = r.choice(names) if names else self.new_name()
        if not names:
            self.set(name, ty, scope, pad, 2)
        members = r.sample(MEMBERS[ty], len(MEMBERS[ty]))
        after, of = self.new_name(), r.choice(["int", "str", "E1", "E4 | None", "list[int]"])
        self.declared[after] = of
        if "|" in of or of[0] == "l":
            self.lines.append(f"{pad}{after}: {self.written(of)}")
        groups = []
        while members:
            count = r.choice([1, 1, 1, 2])
            groups.append(members[:count])
            members = members[count:]
        is_match = r.random() < 0.5
        if is_match:
            self.lines.append(f"{pad}match {name}:")
        for number, group in enumerate(groups):
            if is_match:
                self.lines.append(f"{pad}    case {' | '.join(group)}:")
            else:
                word = "if" if number == 0 else "elif"
                test = f"{name} is {group[0]}" if len(group) == 1 else f"{name} in ({', '.join(group)})"
                is_else = number and number == len(groups) - 1 and r.random() < 0.5
                self.lines.append(f"{pad}else:" if is_else else f"{pad}{word} {test}:")
            self.way(dict(scope), depth + 1 + is_match, loop, returns, nest - 1, after, of)
        scope[after] = of

    def way(self, scope, depth, loop, returns, nest, after, ty) -> None:
        if after and "|" in ty:
            start = len(self.lines)
            super().way(scope, depth, loop, returns, nest, None, ty)
            if not re.match(r" *(break|continue|return|raise)\b", self.lines[-1]) or len(self.lines) == start:
                self.lines.append(f"{'    ' * depth}{after} = {self.expr(ty, scope, 1)}")
            return
        super().way(scope, depth, loop, returns, nest, after, ty)

    def can_match(self, ty: str) -> bool:
        return ty in MEMBERS or ty.removesuffix(" | None") in MEMBERS or ty == "Tag" or super().can_match(ty)

    def shape(self, ty: str, found: dict[str, str], depth: int, names: bool) -> tuple[str, bool]:
        r = self.r
        if ty in MEMBERS:
            more = {"E1": ["Color()"], "E2": ["1", "5", "Level()"], "E3": ["'off!'", "'on'"], "E4": ["Way()"]}[ty]
            one = lambda: r.choice(MEMBERS[ty] * 2 + more[:-1])
            return r.choice([one, one, lambda: " | ".join(r.sample(MEMBERS[ty], 2))])(), False
        if ty == "Tag":
            one = lambda t: self.pattern(t, found, depth - 1, names)[0]
            return r.choice([
                lambda: f"Tag({one('E1')})",
                lambda: f"Tag({one('E1')}, {one('E2')})",
                lambda: f"Tag(level={one('E2')})",
                lambda: f"Tag(way={one('E4 | None')})",
            ])(), False
        return super().shape(ty, found, depth, names)

    def expr(self, ty: str, scope: dict[str, str], depth: int) -> str:
        r = self.r
        if depth <= 0 or r.random() > 0.13:
            return super().expr(ty, scope, depth)
        e = lambda t: self.expr(t, scope, depth - 1)
        # The iterable of a comprehension can't have a `:=`.
        quiet = lambda t: self.without_sets(lambda: e(t))
        any_enum = lambda: r.choice([*MEMBERS])
        c = self.new_name("c")
        ways = []
        if ty == "int":
            ways = [
                lambda: f"({e('E2')} {r.choice(['+', '-', '*', '^', '|', '&'])} {e('int')})",
                lambda: f"({e('int')} {r.choice(['+', '-', '*', '^', '|', '&'])} {e('E2')})",
                lambda: f"({e('E2')} {r.choice(['+', '-', '*'])} {e('E2')})",
                lambda: f"int({e('E2')})",
                lambda: f"{r.choice(['-', '~', '+'])}{e('E2')}",
                lambda: f"abs({e('E2')})",
                lambda: f"len({ENUM_KINDS[any_enum()]})",
                lambda: f"{e('C1')}.get({e('E1')}, {e('int')})",
                lambda: f"len({e('Q1')})",
                lambda: f"({e('I1')} + {e('int')})",
                lambda: f"{e('I1')}",
                lambda: f"[1, 2, 3, 4, 5, 6, 7][{r.choice(MEMBERS['E2'])}]",
                lambda: f"sum({c}.value for {c} in {r.choice(['Color', 'Level'])})",
                lambda: f"{e('list[E1]')}.count({e('E1')})",
                lambda: f"({e('int')} // ({e('E2')} or 2))",
                lambda: f"({{{', '.join(f'{m}: {e("int")}' for m in MEMBERS['E1'])}}})[{e('E1')}]",
            ]
        elif ty == "float":
            ways = [
                lambda: f"({e('E2')} {r.choice('+-*')} {e('float')})",
                lambda: f"float({e('E2')})",
                lambda: f"({e('E2')} / 4)",
            ]
        elif ty == "bool":
            one = any_enum()
            ways = [
                lambda: f"({e(one)} {r.choice(['is', 'is not', '==', '!='])} {e(one)})",
                lambda: f"({e(one)} {r.choice(['is', '==', '!='])} {r.choice(MEMBERS[one])})",
                lambda: f"({e(one)} {r.choice(['in', 'not in'])} ({', '.join(r.sample(MEMBERS[one], 2))}))",
                lambda: f"({e(one)} in {e(f'list[{one}]')})",
                lambda: f"({e(one)} in {ENUM_KINDS[one]})",
                lambda: f"({e('E2')} {r.choice(['<', '<=', '>', '>=', '==', '!='])} {e(r.choice(['E2', 'int', 'float']))})",
                lambda: f"({e('int')} {r.choice(['<', '<=', '>', '>=', '==', '!='])} {e('E2')})",
                lambda: f"({e('E3')} {r.choice(['<', '<=', '==', '!='])} {e(r.choice(['E3', 'str']))})",
                lambda: f"({e('str')} {r.choice(['==', '!=', 'in'])} {e('E3')})",
                lambda: f"bool({e(one)})",
                lambda: f"(not {e(r.choice(['E2', 'E3']))})",
                lambda: f"({e('E1')} in {e('C1')})",
                lambda: f"({e('E4')} in {e('Q1')})",
                lambda: f"({e('Q1')} {r.choice(['==', '!=', '<=', '>'])} {e('Q1')})",
                lambda: f"({e('Tag')} {r.choice(['==', '!='])} {e('Tag')})",
                lambda: f"({e('C1')} == {e('C1')})",
                lambda: f"({e('E4 | None')} {r.choice(['is', 'is not'])} None)",
                lambda: f"any({c} is {e('E1')} for {c} in {quiet('list[E1]')})",
                lambda: f"({e('list[' + one + ']')} == {e('list[' + one + ']')})",
            ]
        elif ty == "str":
            one = any_enum()
            ways = [
                lambda: f"{r.choice(['str', 'repr'])}({e(r.choice([one, 'Tag', 'list[E1]', 'C1', 'C2']))})[:40]",
                lambda: f"({e('E3')} + {e(r.choice(['str', 'E3']))})[:20]",
                lambda: f"{e('E3')}.{r.choice(['upper', 'title', 'strip'])}()",
                lambda: f"{e('E3')}[{r.choice([':2', '1:', '::-1'])}]",
                lambda: f"{e('C2')}.get({e('E2')}, {e('str')})",
                lambda: f"('ab' * {e('E2')})[:20]",
                lambda: f"', '.join({c}.name for {c} in {ENUM_KINDS[one]})",
                lambda: f"f\"{{({e(one)})}}{{({e('E2')}):>4}}\"",
                lambda: f"', '.join({e('list[E3]')})[:30]",
            ]
        elif ty == "list[int]":
            ways = [
                lambda: f"[{c}.value for {c} in {r.choice(['Color', 'Level', quiet('list[E1]'), quiet('list[E2]')])}]",
                lambda: f"list({e('C1')}.values())",
                lambda: f"Ints({e(ty)})",
                lambda: "Ints()",
                lambda: f"[{e('int')} for {c} in range({r.choice(MEMBERS['E2'])})]",
            ]
        elif ty == "list[str]":
            ways = [lambda: f"[{c}.name for {c} in {ENUM_KINDS[any_enum()]}]"]
        elif ty == "O1":
            ways = [
                lambda: f"({{{c}.name: {c}.value for {c} in Color}})",
                lambda: f"Numbers({e('O1')})",
                lambda: "Numbers()",
            ]
        if not ways:
            return super().expr(ty, scope, depth)
        return r.choice(ways)()

    def new(self, ty: str, scope: dict[str, str], depth: int, e) -> str:
        r = self.r
        c = self.new_name("c")
        quiet = lambda t: self.without_sets(lambda: e(t))
        if ty in MEMBERS:
            name = ENUM_KINDS[ty]
            if depth <= 0 or r.random() < 0.4:
                return r.choice(MEMBERS[ty] + ["Color.ROSE"] * (ty == "E1"))
            ways = [
                lambda: f"list({name})[{e('int')} % {len(MEMBERS[ty])}]",
                lambda: f"({e(ty)} if {self.condition(scope, depth - 1)} else {e(ty)})",
                lambda: f"{name}[{r.choice(MEMBERS[ty]).split('.')[1]!r}]",
                lambda: f"pick({e('tuple[' + ty + ', ...]')}, {e(ty)})" if ty != "E3" else r.choice(MEMBERS[ty]),
                lambda: {
                    "E1": f"Color({e('int')} % 3 + 1)",
                    "E2": f"{r.choice(['min', 'max'])}({e('E2')}, {e('E2')})",
                    "E3": f"Status({r.choice(['on', 'off!', ''])!r})",
                    "E4": f"Way(({e('int')} % 2, 1))",
                }[ty],
                lambda: f"{r.choice(['min', 'max'])}({name}, key=lambda {c}: {c}.{r.choice(['name', 'value'])})",
                lambda: f"next(({c} for {c} in {name} if {self.condition(scope | {c: ty}, 1)}), {e(ty)})",
            ]
            return r.choice(ways)()
        if ty == "Tag":
            if depth <= 0:
                return "Tag(Color.RED)"
            return f"Tag({e('E1')}{r.choice(['', f', {e("E2")}', f', way={e("E4 | None")}', f', {e("E2")}, {e("E4")}'])})"
        if ty == "I1":
            return f"UserId({e('int') if depth > 0 else self.constant('int')})"
        if ty == "Q1":
            ways = ["({Way.NORTH})", "({Way.EAST, Way.NORTH, Way.EAST})"]
            if depth > 0:
                ways += [
                    f"({e('Q1')} {r.choice('|&-^')} {e('Q1')})",
                    f"set({e('list[E4]')})",
                    f"({{{e('E4')}, {e('E4')}}})",
                    "set(Way)",
                ]
            return r.choice(ways)
        if ty == "C1":
            ways = ["({Color.RED: 1})", "({Color.GREEN: 2, Color.ROSE: 3})"]
            if depth > 0:
                inner = scope | {c: "E1"}
                ways += [f"({{{e('E1')}: {e('int')}, {e('E1')}: {e('int')}}})", f"({e('C1')} | {e('C1')})"]
                ways += [f"({{{c}: {self.expr('int', inner, 1)} for {c} in {r.choice(['Color', quiet('list[E1]')])}}})"]
            return r.choice(ways)
        if ty == "C2":
            ways = ["({Level.LOW: 'low'})", "({Level.TOP: '', Level.NONE: 'x'})"]
            if depth > 0:
                ways += [f"({{{e('E2')}: {e('str')}}})", f"({{{c}: {c}.name for {c} in Level}})"]
            return r.choice(ways)
        if re.fullmatch(r"tuple\[E\d, \.\.\.\]", ty):
            return f"rows({', '.join(self.expr(ty[6:8], scope, 0) for _ in range(r.randint(1, 3)))})"
        if ty[:6] == "list[E" and "|" not in ty and depth > 0 and r.random() < 0.6:
            item = ty[5:-1]
            name = ENUM_KINDS[item]
            inner = scope | {c: item}
            ways = [
                lambda: f"list({name})",
                lambda: f"[*{name}]",
                lambda: f"[{c} for {c} in {name} if {self.condition(inner, 1)}]",
                lambda: f"sorted({r.choice([name, e(ty)])}, key=lambda {c}: {c}.{r.choice(['value', 'name'])}{r.choice(['', ', reverse=True'])})",
                lambda: f"list(reversed({name}))",
                lambda: f"[{e(item)}, *{e(ty)}]",
            ]
            if item in ("E2", "E3"):
                ways.append(lambda: f"sorted({r.choice([name, e(ty)])})")
            if item == "E1":
                ways += [lambda: f"[*{e('C1')}]", lambda: f"list({e('C1')})"]
            return r.choice(ways)()
        return super().new(ty, scope, depth, e)

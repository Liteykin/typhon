"""Members of `IntEnum`, `StrEnum` and `(str, Enum)` work as numbers and texts."""

from enum import Enum, IntEnum, StrEnum, auto


class Level(IntEnum):
    NONE = 0
    LOW = 1
    MID = 5
    HIGH = 10


class Status(StrEnum):
    ACTIVE = auto()
    GONE = "gone"


class Kind(str, Enum):
    A = "a"
    B = "b"


class Code(int, Enum):
    OK = 200
    MISSING = 404


class Color(Enum):
    RED = 1
    GREEN = 2


def takes(n: int) -> int:
    return n * 2


def shout(s: str) -> str:
    return s.upper() + "!"


a, b = Level.LOW, Level.HIGH
print(a < b, a <= b, a > b, a == 1, 1 == a, a != 5, b >= 10, a < 2.5, Level.LOW == Level.HIGH)
print(a + b, a + 1, 10 - b, a * 2.5, -b, b // 3, b / 4, +a, ~a, a | 6, abs(b), int(b), float(a))
print(
    takes(b.value), [10, 20, 30][a], "ab" * a, max(a, b), min(Level), sorted([b, a, Level.MID]), sum([a.value, b.value])
)
for i in range(a):
    print("round", i)
if Level.NONE:
    print("no")
if a and not Level.NONE:
    print("yes")
print(f"{b:>5}|{b:03d}|{a}|{Status.GONE:>8}|{Kind.A:>8}|{Color.RED:<12}|{Code.OK:>9}|{b!r:>20}")
print(Status.ACTIVE == "active", "gone" == Status.GONE, Status.ACTIVE != "x", Status.ACTIVE + "!", "x" + Status.GONE)
print(Status.GONE.upper(), Status.GONE.startswith("g"), len(Status.GONE), Status.GONE[0], shout(Status.ACTIVE.value))
print(Kind.A == "a", Kind.B.upper(), Kind.A, Code.OK == 200, Code.OK, Code.OK + 1, repr(Code.MISSING))
table: dict[str, int] = {"active": 1, "gone": 2}
print(table[Status.GONE], Status.ACTIVE in table, "act" in Status.ACTIVE, Status.GONE in ("gone", "x"))
low: int = Level.LOW.value
names: list[int] = [Level.LOW.value, int(Level.HIGH), 7]
print(low, names, Level.LOW < Level.MID < Level.HIGH, 0 < a <= 5, "%d %s %5d" % (a, b, b))


def level_of(n: int) -> Level:
    if n >= Level.HIGH:
        return Level.HIGH
    return Level.LOW if n >= 1 else Level.NONE


def as_int(x: Level) -> int:
    return x.value


def maybe(x: Level | None) -> int | None:
    return x.value if x else None


print(level_of(12), level_of(3), level_of(-1), as_int(b), maybe(b), maybe(None))
print({Level.LOW: "low"}[Level.LOW], {s: len(s) for s in Status}, sorted(Status), max(Status))
total = 0
total += Level.HIGH
total -= Level.LOW
print(total, bool(Level.NONE), bool(Level.LOW), bool(Color.RED))
match b:
    case 10:
        print("ten")
    case _:
        print("other")
match Status.GONE:
    case "gone":
        print("text")
    case _:
        print("other")
print(str(Level.LOW) + "|" + str(Status.GONE) + "|" + str(Kind.A) + "|" + str(Code.OK))
print(
    5 in (Level.LOW, Level.MID), Level.LOW in (Level.HIGH, 1), 7 not in [Level.LOW, Level.MID], "gone" in {Status.GONE}
)
print(Kind.A in ("a", "b"), Kind.A in [Kind.B], Color.RED in (Color.GREEN, Color.RED))
steps = [Level.LOW, Level.HIGH]
steps.sort(reverse=True)
print(steps, steps.index(Level.LOW), [s * 2 for s in steps], "-" * Level.MID, Status.GONE * 2)
print("a gone b".split(Status.GONE), ",".join([Status.GONE.value, "x"]), Status.GONE.replace("g", Status.GONE))
print([n for n in Status.GONE], "one" + Status.GONE.title(), Level.MID % 3, round(Level.HIGH / 4))

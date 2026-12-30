"""Objects that only live inside of a function, and exceptions that are caught where they were
raised, are never made. Whatever a program can still see of them has to stay.
"""


class Refused(Exception):
    def __init__(self, code: int, text: str) -> None:
        super().__init__(text)
        self.code = code


class Vector:
    def __init__(self, x: float, y: float) -> None:
        self.x = x
        self.y = y

    def __add__(self, other: "Vector") -> "Vector":
        return Vector(self.x + other.x, self.y + other.y)

    def scaled(self, by: float) -> "Vector":
        return Vector(self.x * by, self.y * by)


class Counter:
    def __init__(self, start: int) -> None:
        self.count = start
        self.name: str | None = None
        self.items: list[int] = []

    def add(self, by: int) -> None:
        self.count += by


def check(value: int) -> int:
    if value % 5 == 0:
        raise Refused(value, f"five {value}")
    if value % 7 == 0:
        raise Refused(-value, "seven")
    if value % 11 == 0:
        raise ValueError("eleven", value)
    return value


# Several ways lead to each handler, and some handlers look at more than others.
def codes(count: int) -> tuple[int, int, int]:
    total, texts, others = 0, 0, 0
    for value in range(1, count):
        try:
            total += check(value)
        except Refused as error:
            total += error.code * 1000
            texts += len(str(error))
        except ValueError:
            others += 1
    return total, texts, others


print(codes(100))

kept: list[Refused] = []
for value in range(10, 16):
    try:
        check(value)
    except Refused as error:
        error.code += 1
        kept.append(error)
    except ValueError as error:
        print(error)
print([(error.code, str(error), repr(error)) for error in kept])


# What went on before and where it was can still be seen, if somebody looks.
def again(value: int) -> str:
    try:
        try:
            check(value)
        except Refused as error:
            if error.code < 0:
                raise
            raise KeyError(error.code) from error
    except KeyError as error:
        return f"{error!r}"
    except Refused as error:
        return f"{error!r} {error.code}"
    return "fine"


print(again(10), again(14), again(1))


def inside(value: int) -> str:
    try:
        check(value)
    except Refused as error:
        first = str(error)
        try:
            check(value + 5)
        except Refused as other:
            return f"{first}, {other}, {other.code + error.code}"
        return first
    return "nothing"


print(inside(5), "|", inside(9), "|", inside(14), "|", inside(20))


# Objects that are only there in between.
def path(steps: int) -> Vector:
    at, speed = Vector(0.0, 0.0), Vector(1.0, 0.5)
    for i in range(steps):
        speed = speed + Vector(0.0, -0.125).scaled(float(i % 3))
        at = at + speed.scaled(0.25)
    return at


end = path(1000)
print(end.x, end.y)


def in_branches(n: int) -> str:
    one = Counter(n)
    if n % 2 == 0:
        one.name = f"even {n}"
        one.add(1)
    elif n > 5:
        one.name = "large"
    for i in range(n):
        one.add(i)
        if i == 3:
            one.items.append(i)
    return f"{one.count} {one.name} {one.items}"


print([in_branches(n) for n in range(8)])


def swapped(a: str, b: str) -> str:
    one, two = Counter(1), Counter(2)
    one.name, two.name = a + "!", b + "?"
    one.name, two.name = two.name, one.name
    first = one.name
    one.name = None
    assert one is not two and one is not None
    return f"{first} {one.name} {two.name} {one.count + two.count}"


print(swapped("a", "b"), swapped("", "long enough to need more room"))


def large(n: int) -> int:
    one = Counter(n)
    one.count *= n
    one.count *= n
    return one.count


print(large(3), large(10**9), large(-(10**12)))


def chain(n: int) -> int:
    outer = Counter(0)
    outer.items = [n]
    middle = Counter(1)
    middle.items = outer.items
    middle.items.append(n + 1)
    outer.items = [0]
    return sum(middle.items) * 10 + sum(outer.items) + len(outer.items)


print(chain(4), chain(-2))
last: Refused | None = None
for value in (3, 5, 7):
    try:
        check(value)
    except Refused as error:
        last = error
print(last.code if last is not None else 0)
try:
    print(inside(5), check(5))
except Refused as error:
    print(error.code, error)

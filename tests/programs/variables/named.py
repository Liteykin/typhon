"""`:=` in conditions, loops, comprehensions and arguments."""

from collections.abc import Iterator


class Box:
    def __init__(self, size: int) -> None:
        self.size = size
        self.next: Box | None = None

    def grow(self) -> int:
        while (size := self.size) < 10:
            self.size = size * 2 + 1
        return size


def look(xs: list[int], x: int) -> Box | None:
    if x in xs:
        return Box(x)
    return None


def size(xs: list[int], x: int) -> int:
    return box.size if (box := look(xs, x)) else -1


def sizes(xs: list[int]) -> list[int]:
    return [box.size for x in range(5) if (box := look(xs, x)) is not None]


def chain(box: Box | None) -> int:
    total = 0
    while box:
        total += box.size
        box = box.next
    return total


def words(text: str) -> dict[str, int]:
    return {word: len(word) for w in text.split(",") if (word := w.strip())}


def last_word(text: str) -> str:
    if any(len(word := w) > 3 for w in text.split()):
        return word
    return "none"


def all_small(xs: list[int]) -> str:
    if all((bad := x) < 10 for x in xs):
        return "ok"
    return f"bad {bad}"


def nested(xs: list[list[int]]) -> int:
    n = 0
    out = [[(n := n + y) for y in x] for x in xs]
    print(out)
    return n


def either(a: int, b: int) -> int:
    x = 0
    if a > 3 or (x := b * 2) > 10:
        return x
    return -x


def mixed(a: int) -> str:
    if (s := str(a)) and len(s) > 1 and (t := s[1:]) != "0":
        return t + s
    elif (u := a * 3) > 5:
        return f"{u}{s}"
    return s


print(Box(1).grow(), Box(20).grow())
print(size([1, 2], 2), size([1, 2], 3), sizes([1, 3, 9]))
a = Box(1)
a.next = Box(5)
print(chain(a), chain(None))
print(words("a, bcd,, ef "), last_word("a bcd efgh hijkl"), last_word("a"))
print(all_small([1, 2, 30, 4]), all_small([]), all_small([1]))
print(nested([[1, 2], [3], []]))
print(either(5, 1), either(1, 9), either(1, 2))
print(mixed(1), mixed(2), mixed(10), mixed(123))
print((y := 5) + y, f"{(z := y * 2)} {z}")
lines = ["a", "b", "", "c"]
at = 0


def read() -> str:
    global at
    at += 1
    return lines[at - 1]


while line := read():
    print(line)
print(at, repr(line))


def first_of(xs: list[int]) -> int:
    if (n := len(xs)) > 2:
        return n * 10
    return n


def both(a: int, b: int) -> int:
    if (x := a + 1) > 3 and (y := b + x) > 5:
        return x * y
    return x


def loop(limit: int) -> list[int]:
    out: list[int] = []
    i = 0
    while (square := i * i) < limit:
        i += 1
        if square % 2 == 0:
            continue
        out.append(square)
    else:
        out.append(-square)
    return out


def find(names: list[str], start: str) -> str | None:
    for name in names:
        if name.startswith(start):
            return name
    return None


def show(names: list[str]) -> None:
    if (found := find(names, "b")) is not None:
        print(found.upper())
    if found := find(names, "c"):
        print(found + "!")
    else:
        print("nothing", found)


def comp(xs: list[int]) -> tuple[list[int], int]:
    last = 0
    out = [last := x * 2 for x in xs if x != 3]
    return out, last


def total(xs: list[int]) -> list[int]:
    t = 0
    return [t := t + x for x in xs]


def pick(flag: bool) -> int:
    n = 1
    k = (n := 5) if flag else (n := 7)
    return n * 100 + k


def values(a: int) -> int:
    print((b := a + 1), b * 2, sep="|")
    return b


print(first_of([1, 2, 3]), first_of([1]))
print(both(1, 2), both(5, 1), both(3, -4))
print(loop(60))
show(["ann", "bob"])
show(["cid", "bob"])
print(comp([1, 2, 3, 4, 3]), total([1, 2, 3, 4]))
print(pick(True), pick(False), values(3))
if (m := 7) > 5:
    print(m)
while (m := m - 1) > 3:
    print(m)
print(m)
if any((hit := v) > 2 for v in [1, 2, 3, 4]):
    print(hit)


# Numbers over 64 bits, a generator, and more than one loop.
def powers(limit: int) -> int:
    n = 1
    while (big := n**5) < limit:
        n *= 7
    return big


def halves(n: int) -> Iterator[int]:
    while (n := n // 2) > 0:
        yield n


def pairs(xs: list[int]) -> list[tuple[int, int]]:
    out: list[tuple[int, int]] = []
    for x in xs:
        while (y := x * 2) < 50:
            x = y
            if (z := x + 1) % 3 == 0:
                break
            out.append((y, z))
        else:
            out.append((-1, y))
    return out


print(powers(10**30), list(halves(100)), pairs([1, 2, 30]))
w = i = 0
print(next((w for v in [3, 5, 8] if (w := v * 2) > 9), 0), w)
print([y := 1, y**2], {(k := "a"): (n := 2)}, k, n, xs[i := 1] if (xs := [1, 2]) else 0, i)

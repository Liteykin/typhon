"""Texts as attributes that grow, as fields that can be `None`, and as items."""

from dataclasses import dataclass


@dataclass
class User:
    name: str
    tags: list[str]
    note: str | None = None

    def label(self) -> str:
        if self.note is None:
            return self.name
        return self.name + " (" + self.note + ")"


@dataclass
class Point:
    x: int
    name: str = "p"


class Log:
    def __init__(self) -> None:
        self.text = ""
        self.lines: list[str] = []

    def add(self, line: str) -> None:
        self.text += line + "\n"
        self.lines.append(line)

    def twice(self) -> str:
        self.add("twice")
        return "!"


total = ""


def note(text: str) -> None:
    global total
    total += text
    total += "."


def pick(n: int) -> str | None:
    return None if n == 0 else "n" + str(n)


def longest(words: list[str]) -> str:
    best = ""
    for w in words:
        if len(w) > len(best):
            best = w
    return best


def words_of(line: str) -> list[str]:
    out: list[str] = []
    word = ""
    for c in line:
        if c.isalpha():
            word += c
        elif word:
            out.append(word)
            word = ""
    if word:
        out.append(word)
    return out


u = User("ann", ["a", "b"])
print(u, u.label(), u == User("ann", ["a", "b"]), u == User("bob", []))
u.note = "x" * 3
u.name += "a"
u.tags[0] += "!"
u.tags += ["c"]
print(u, u.label())
p, q = Point(1), Point(1, "p")
print(p == q, p, Point(2, "z").name, [p, q], p.name + q.name)
log = Log()
for i in range(3):
    log.add(f"line {i}")
log.text += log.twice()
print(repr(log.text), log.lines, len(log.text))
note("a")
note("b" * 3)
print(total)
for i in range(3):
    value = pick(i)
    print(value, value is None, value == "n1", value or "none", f"{value}", str(value))
print(longest("the longest word here".split()), words_of("Hello, big world!  x"))
s = "abc"
t = s
s += "d"
print(s, t, s is not None)
xs = ["b", "a", "c"]
xs[0], xs[1] = xs[1], xs[0]
print(xs, ["a"] * 3, xs + ["z"], [w * 2 for w in xs if w != "a"], sorted(xs, key=lambda w: -ord(w)))
a, b = "one", "two"
a, b = b, a
print(a, b, (a, b) < (b, a), max((1, "x"), (1, "y")), min(["q", "p"], key=lambda w: w))
grid = [["." for _ in range(4)] for _ in range(2)]
grid[1][2] = "#"
for row in grid:
    print("".join(row))
print("yes" if "a" in "cat" else "no", not "", not "x", "" or "default", "x" and "y")
while len(t) < 10:
    t += t
print(t, all(c == "a" or c in "bc" for c in t), any(c == "z" for c in t))
print(1, "a" + "b", 2.5, True, None, sep=" | ")
print()
print("")
print(f"{'a' if len(s) > 2 else 'b'}{s[0]}{s[-1]!r}{len(s):>4}{xs[0]}{u.name}")

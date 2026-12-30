"""Operators, attributes and calls that only some types of a union know."""


class Dog:
    name = "d"

    def speak(self) -> str:
        return "woof"


class Point:
    x: int | str = 1


def add(x: int | str, y: int | float, z: int | str | None) -> None:
    print(x + 1)
    print(y & 1)
    print(~y)
    print(z + 1)


def attribute(x: int | str, w: list[int] | str | Dog, v: list[int] | dict[str, int]) -> None:
    print(x.upper())
    print(w.speak())
    v.append(1)


def items(x: int | str, w: list[int] | str | Dog, v: list[int] | str) -> None:
    print(x[0], v[0])
    print(w[0])


def loop(x: int | str, v: list[int] | str) -> None:
    for i in v:
        print(i)
    a, b = x


def built_in(x: int | str, y: int | float, z: int | str | None) -> None:
    print(len(x), len(z))
    print(sum([y, y]))
    print(f"{y:d}", f"{x:.2f}")


def text(x: int | str) -> None:
    print("a" + x)


def compare(x: int | str, y: int | float) -> None:
    print(x < 3)
    print(y == "a", x == 1.5)
    print(x is 1)


def look(x: int | str, y: int | float) -> None:
    print(x in ["a"], x in [1.5], y in "abc")


def change(y: int | float) -> None:
    y += "a"


def g(x: int) -> int:
    return x


def h(x: list[int | str]) -> int | str:
    x.append(1.5)
    x[0] = None
    return 1.5


def k(p: Point, v: int | str) -> None:
    g(v)
    g(p.x)
    h([1, 2])
    numbers = [1, 2]
    h(numbers)
    p.x = 1.5
    if isinstance(p.x, int):
        k(p, 1)
        g(p.x)
    d: dict[int | list[int], str] = {}
    s = 1
    s = "a"
    t = 1 if v else "a"
    g(t)
    match v:
        case int():
            print("int")
    for q in [1, "a"]:
        g(q)


def m(v: int | str) -> int:
    if isinstance(v, int):
        return v
    elif isinstance(v, str):
        return len(v)


class Machine:
    state: int | str = 0

    def step(self) -> None:
        self.state = "done"

    def look(self) -> int:
        return 1

    def run(self) -> int:
        if isinstance(self.state, int):
            self.look()
            print(self.state + 1)
            self.step()
            return self.state + 1
        return 0


xs = [1, 2.5]
ys = {"a": 1, "b": 2.5}
zs = [1, "a", 2.5]
print(xs, ys, zs)
v = 1 if xs else 2.5
w: int | float = 1 if xs else 2.5
q = w if xs else "a"
print(q + 1)
r = [w, "a"]
print(r)
c: int | str = 1
c = 2.5
c = None

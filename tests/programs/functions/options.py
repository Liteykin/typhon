"""`**options` in functions, methods and `__init__`, and what a wrong call says."""


def show(title: str, level: int = 1, **options: int) -> str:
    return f"{title} {level} {options}"


def outer(**options: int) -> str:
    return show("outer", **options)


def names(*parts: str, sep: str = "-", **more: str) -> str:
    more["added"] = "yes"
    return sep.join(parts) + str(sorted(more.items()))


class Box:
    def __init__(self, size: int, **extra: str) -> None:
        self.size = size
        self.extra = extra

    def update(self, **extra: str) -> None:
        self.extra.update(extra)
        self.extra |= extra

    def scaled(self, by: int = 2, **options: int) -> int:
        return self.size * by + sum(options.values())


class Big(Box):
    def __init__(self, **extra: str) -> None:
        super().__init__(100, **extra, kind="big")

    def scaled(self, by: int = 3, **options: int) -> int:
        return super().scaled(by, **options) + 1


def order(**values: int) -> list[str]:
    return [f"{k}={v}" for k, v in values.items()]


def tick(n: int) -> int:
    print("tick", n)
    return n


def options(**flags: bool) -> list[str]:
    return [name for name, on in flags.items() if on]


print(show("a"), show("b", 2), show("c", level=3), show("d", width=5, level=4, height=6))
print(show(title="e", x=1), outer(), outer(a=1), outer(level=7, b=2))
print(names("a", "b"), names("a", "b", sep="+", x="1", y="2"), names())
b = Box(3, color="red")
b.update(color="blue", name="box")
b.update()
print(b.size, b.extra, b.scaled(), b.scaled(5), b.scaled(x=1, y=2), b.scaled(**{"by": 10, "z": 1}))
boxes: list[Box] = [b, Big(a="1")]
print([x.scaled() for x in boxes], [x.scaled(q=5) for x in boxes], boxes[1].extra)
print(order(z=tick(1), a=tick(2), m=tick(3)), order(**{"b": 1, "a": 2}, c=3), order())
d = {"p": 1}
print(order(**d), d, order(q=2, **d), options(debug=True, quiet=False, fast=True))
for bad in range(6):
    try:
        match bad:
            case 0:
                print(show("x", 1, **{"level": 2}))
            case 1:
                print(show("x", w=1, **{"w": 2}))
            case 2:
                print(show("x", level=1, **{"level": 2}))
            case 3:
                print(show("x", **{"title": 2}))
            case 4:
                print(b.scaled(1, **{"by": 2}))
            case 5:
                print(show("x", **{"w": 2}, w=1))
    except TypeError as e:
        print("TypeError", e)
f = lambda **kw: len(kw)
print(f(a=1, b=2), f())


def later(**kw: list[int]) -> int:
    kw["x"].append(4)
    return sum(len(v) for v in kw.values())


xs = [1]
print(later(x=xs, y=xs), xs)

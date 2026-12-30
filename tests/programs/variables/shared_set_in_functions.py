"""The same for variables of a module, of the function around and for objects."""


class Box:
    def __init__(self, n: int) -> None:
        self.n = n


total = 1


def grow() -> list[int]:
    global total
    return [total + (total := total * 2) for _ in range(4)]


def outer(p: int, b: Box) -> None:
    def inner() -> int:
        nonlocal p
        return sum(p + (p := p + 1) for _ in range(3))

    def boxes() -> list[int]:
        nonlocal b
        return [b.n + (b := Box(b.n + 1)).n for _ in range(3)]

    print(inner(), p, [p + inner() for _ in range(2)], p)
    print(boxes(), b.n, {p: (p := p + c) for c in range(3)}, p, {p + (p := p * 2) for _ in range(2)}, p)
    print(any((p := p + 1) % 7 == 0 for _ in range(9)), p, max((p + (p := -p) for _ in range(3)), default=0), p)
    f = lambda k: k + p
    print([f(k) + (p := p + k) for k in range(4)], list(map(f, range(3))), p)


print([total + (total := total + 1) for _ in range(3)], total)
print(grow(), total)
outer(5, Box(1))

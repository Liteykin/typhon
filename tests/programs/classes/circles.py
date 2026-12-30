"""Objects that point at each other in a circle and lose their last owner in the middle of a call."""


class N:
    def __init__(self, next: N | None) -> None:
        self.next = next
        self.kids: list[N] = []

    def take(self) -> N | None:
        old = self.next
        self.next = None
        return old


top: N | None = None


def swap(new: N | None) -> N | None:
    global top
    old = top
    top = new
    return old


def knot(e: N) -> None:
    t = e.next
    if t is not None:
        t.next = e.take()


def knot2(xs: list[N]) -> None:
    x = xs[0]
    x.kids.append(xs.pop())


def knot3() -> None:
    t = top
    if t is not None:
        t.next = swap(None)


knot(N(N(None)))
knot2([N(None)])
swap(N(None))
knot3()
print(top is None)


class M:
    def __init__(self, v: int, next: M | None) -> None:
        self.next = next

    def grow(self, kid: M) -> M:
        self.next = kid
        return self


g2: list[M] = [M(2, None) for c2 in range(3)]
for i17 in g2:
    i17 = i17.grow(g2.pop(0))

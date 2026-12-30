"""No function ever gets there, so the code never runs. It still has to be compiled."""

from collections.abc import Callable


def f(p: Callable[[str], int], n: int) -> int:
    u = (p("a"), (1 if (v := n) else 1), v, (w := n + 1) or 5, w, (x := n) > 3 and (y := n) > 4)
    if p("a") and (z := n):
        return z
    while p("b") or (z := n):
        n = v + w + x
    k = [p("b"), (q := 4), q + 1 if (r := q) else r]
    return u[1] + k[0] + (r or 1) + (t if (t := p("c")) else 2)


print(1)

"""The arguments of max, min and sorted are computed in the order in which they are written."""

from collections.abc import Callable


def say(n: int) -> int:
    print("say", n)
    return n


def by(sign: int) -> Callable[[int], int]:
    print("by", sign)
    return lambda x: x * sign


e: list[int] = []
xs = [3, 1, 2]
print(max(xs, default=say(1), key=by(-1)), max(e, key=by(-1), default=say(1)), min(e, default=None, key=by(1)))
print(min((x for x in xs if x > 1), key=by(1), default=say(4)), max(xs, key=by(1)), max(xs, default=say(2)))
print(sorted(xs, key=by(-1), reverse=say(1) == 1), sorted(xs, reverse=say(0) == 1, key=by(-1)))
print(max("bca", key=ord, default="z"), max(e, default=None), min([2.5, 1.5], key=lambda f: -f, default=0.0))

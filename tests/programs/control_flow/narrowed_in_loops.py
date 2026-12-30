"""What isn't `None` before a loop stays that way, if the loop only sets it to values that are there."""

import sys


class Step:
    def __init__(self, by: int) -> None:
        self.by = by

    def go(self, at: int, seen: list[int]) -> tuple[bool, int, list[int]]:
        return at > 3, at + self.by, seen + [at]


def half(n: int) -> tuple[int, int | None]:
    return n // 2, None if n < 5 else n - 1


def follow(steps: list[Step], at: int | None = None, seen: list[int] | None = None) -> tuple[int, list[int]]:
    seen = [] if seen is None else seen
    if at is None:
        at = len(seen)
    for step in steps:
        is_far, at, seen = step.go(at, seen)
        if is_far:
            seen.append(-1)
    return at, seen


def swap(a: int | None, b: int | None, times: int) -> int:
    if a is None or b is None:
        return 0
    for _ in range(times):
        a, b = b, a + 1
    return a - b


def shrink(n: int | None) -> list[int]:
    found: list[int] = []
    while n is not None:
        found.append(n)
        rest, n = half(n)
        found.append(rest)
    return found


def main(count: int) -> None:
    steps = [Step(count), Step(2), Step(3)]
    print(follow(steps), follow(steps, 7), follow(steps, seen=[count]))
    print(swap(1, count, 5), swap(None, 1, 2), shrink(8), shrink(None))


main(len(sys.argv))

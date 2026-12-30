import random
from collections.abc import Sequence


def show(items: list[bool | None], more: Sequence[int | None]) -> None:
    print(items, [item is None for item in more])


random.seed(5)
print([random.choice((None, False)) for _ in range(9)])
print([random.choice((None, 1.5, 2.5)) for _ in range(9)])
print([random.choice((None, "a", "")) for _ in range(9)])
print(random.sample((None, 5, 0, None), 4), random.choices((None, 0), k=6))
pair: tuple[int | None, int] = (None, 0)
print([random.choice(pair) for _ in range(5)])
show([random.choice((True, None, False)) for _ in range(6)], (None, 0))

"""`partial` of what `partial` returned, and of `max`, `min` and `sorted`."""

from functools import partial


def add(a: int, b: int, c: int = 0) -> int:
    return a * 100 + b * 10 + c


def noted(value: int) -> int:
    print("made", value)
    return value


words = ["cc", "a", "bbb"]

# Of another one
print(partial(partial(add, 1), 2)(3), partial(partial(add, 1), 2)(), partial(partial(add), 1)(2, c=3))
print(partial(partial(partial(add, 1), 2), 3)(), partial(partial(add, 1), c=2)(3))
print(partial(partial(add, noted(1)), noted(2))(noted(3)))
both = partial(partial(add, noted(4)), noted(5))
print(both(), both(noted(6)), both(c=7))

# Of the ones that take any number of values
print(partial(max, 3)(4), partial(max, 3)(1, 2), partial(min, 3, 1)(4), partial(max, words)())
largest = partial(max, 3)
print(largest(4), largest(1, 2), largest(noted(9)))
print(partial(sorted, words)(reverse=True), partial(sorted, reverse=True)(words))
backwards = partial(sorted, reverse=True)
print(backwards(words), backwards([3, 1, 2]))
print(partial(max, default=0)([0][1:]))

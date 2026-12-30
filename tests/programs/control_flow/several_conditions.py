"""Several `if` in one comprehension, and functions inside of a loop with `:=`."""


def shrink(xs: list[int]) -> None:
    while (count := len(xs)) > 0:
        xs.pop()

        def tell() -> int:
            return count

        print(tell())


print([x for x in range(20) if x > 3 if x % 2 if x < 15])
values: list[int | None] = [1, None, 5]
print([value + 1 for value in values if value is not None if value > 2 if value < 9])
print({x: y for x in range(3) if x for y in range(3) if y if y != x})
shrink([1, 2])

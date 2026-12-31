"""Sets with ints of more than 64 bits that `&=` and the like take out, and what the sets do after that."""


def low(n: int) -> int:
    return -(2**63) + n


def show(numbers: set[int]) -> None:
    print(sorted(numbers), len(numbers), 2**64 in numbers, low(5) in numbers)


def cut(start: int) -> None:
    numbers = {start, start + 1, 3, 4, 5}
    numbers &= {3, 4}
    numbers.add(start)
    show(numbers)


# Nothing has large numbers yet, so the smallest of 64 bits is only a number.
small = {low(5), 3}
for k in range(3):
    cut(2**64 + k)

numbers = {low(5), 3, 4, 5, 6}
numbers.add(2**64)
numbers &= small
show(numbers)
numbers.add(2**64)
show(numbers)
show(small)

numbers.intersection_update([3, 4])
numbers.update([2**65, 9])
show(numbers)
numbers &= {2**65, 2**66, 9}
show(numbers)
numbers &= numbers
numbers.remove(2**65)
show(numbers)

mixed: set[int | str] = {2**64, 4, "a"}
mixed &= {"a", 3}
mixed.add(2**70)
print(len(mixed), 2**70 in mixed, 2**64 in mixed)

pairs = {(2**64, "a"), (3, "b"), (low(5), "c")}
pairs &= {(3, "b"), (low(5), "c")}
pairs.add((2**65, "d"))
print(sorted(pairs))

"""A lambda in `map` divides by zero."""


def check(xs: list[int]) -> list[int]:
    return list(map(lambda v: 10 // v, xs))


for x in map(int, ["1", "2"]):
    print(x)
print(list(filter(lambda v: 4 % v == 0, [1, 2])))
print(check([1, 0]))

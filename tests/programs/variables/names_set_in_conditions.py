"""`:=` in the parts of `and`, `or` and `not`, where not every part runs."""


def look(xs: list[int]) -> str:
    if not ((n := len(xs)) > 1 and (first := xs[0]) < 5 or n == 0):
        return f"no {n}"
    return "yes"


def empty(xs: list[int]) -> str:
    while (n := len(xs)) and (last := xs.pop()) != 3:
        print(n, last)
    return f"end {n}"


print(look([1, 2]), look([]), look([7]), look([9, 9]))
print(empty([3, 1, 2]), empty([1]))

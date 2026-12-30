"""Numbers that were large on their way, but fit again where they are looked up."""


def f(xs: list[int], n: int) -> int:
    big = n * 10**18 * 10**18
    small = big // 10**36 % 7
    print(
        small in xs,
        xs.index(small) if small in xs[-(10**30) : 5] else -1,
        xs.count(small),
        {small: 1}.get(small, 0),
        big in xs,
    )
    return small


print(f([1, 2, 3], 3), f([1, 2, 3], 5))
print(sum([1, 2], True), sum([True, True], 3), sum([1.5], 0.5))

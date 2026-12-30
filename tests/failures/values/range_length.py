"""The length of a `range` that has more numbers than a length can say."""


def size(r: range) -> int:
    return len(r)


for power in [3, 18, 19]:
    r = range(10**power)
    print(r, r[-1])
    print(size(r))

"""Loops that add up only some items, with each way to compare them."""


def show(xs: list[int]) -> None:
    above = from_three = same = others = up_to = not_below = 0
    for x in xs:
        if x > 3:
            above += x
    for x in xs:
        if x >= 3:
            from_three += x
    for x in xs:
        if x == 3:
            same += 1
    for x in xs:
        if x != 3:
            others += 1
    for x in xs:
        if x <= 3:
            up_to += x
    for x in xs:
        if not x < 3:
            not_below += 1
    print(above, from_three, same, others, up_to, not_below)
    print(sum(x > 3 for x in xs), sum(x if x != 2 else 7 for x in xs), sum(1 for x in xs if x >= 2))
    print(sum(x * 2 for x in xs if x <= 4), sum(-x for x in xs), sum(~x for x in xs), sum(x & 3 for x in xs))


show([1, 2, 3, 4, 5, 6, 7])
show([])

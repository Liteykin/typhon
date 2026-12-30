"""`:=` inside of comprehensions, and what they go over."""

xs = [1, 2]
print([y for x in (y := xs)])
print([(x := 1) for x in xs])
for x in xs:
    for y in xs:
        if x:
            continue
else:
    pass


def f() -> list[int]:
    for x in [z := 1]:
        pass
    else:
        return [z]
    return [w for w in xs if (v := w)]


print(f())

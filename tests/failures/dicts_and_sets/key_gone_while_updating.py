"""`d[key] += f()`, where the call empties the dictionary, and a key that is gone after it."""

d = {1: 2, 5: 6}


def f(n: int) -> int:
    d.clear()
    return n


d[1] += f(3)
print(d)
d[5] = d[5]

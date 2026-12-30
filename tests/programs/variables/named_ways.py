"""What `:=` sets where only some of the parts of an expression run."""

from collections.abc import Iterator


def half(x: int) -> int | None:
    return x // 2 if x % 2 == 0 else None


def last(text: str) -> str:
    return text[-1:]


# The last part of an `and` is nothing but a `:=`.
for n in [1, 2, 3, 4]:
    if n > 1 and (h := half(n)):
        print(n, h)
    if n < 3 and (word := last("ab" * n)) and (more := word * 2):
        print(word, more)
    if not (n > 1 and (k := n * 2) > 4):
        k = -1
    print(k)

n = 0
while (n := n + 1) < 3 and (rest := [n]):
    print(rest, len(rest))
print(n)

# The `else` changes what the other way keeps.
i, v = 7, 0
if any((v := c) > 2 for c in [1, 3, 5]):
    print("found", v)
else:
    i = 1
print(i)
if all((v := c) > 2 for c in [3, 1, 5]):
    print("all")
else:
    i += v
print(i, v)

# A test that sets something does that for the rounds that it leaves out too.
v = 400
print(next((v for c in [1, 2] if (v := c * 0)), 5), v)
print(next((v for c in [1, 2] if (v := c - 1)), 5), v)
print([v for c in [2, 1] if (v := c - 1)], v)
t = s = 0
print([(t := v + c) for c in [2, 1, 4, 1] if (v := c - 1) and c != 4], v, t)
print({(t := v): c for c in [2, 1, 4, 1] if not (v := c - 1) or c == 4}, v, t)
print(sum(v + d for c in [2, 1] if (v := c - 1) for d in [1, 2] if (t := d) > 1), v, t)
for q in [1, 2, 3]:
    if any((t := q + c) > 4 for c in [1, 2] if (s := c * q) != 2):
        print(q, t, s)
    else:
        print("no", q, t, s)

# Tests between several `for`.
lists = [[1, 2], [], [3]]
print([d for c in lists if c for d in c], [d for c in lists if c for d in c if d > 1])
print({d: size for c in lists if (size := len(c)) for d in c})


# Parts that can't run, because a number before them decides.
def never(p: int) -> int:
    v = 8 if 1 else (w if (w := 1) else 1)
    u = (t if (t := 3) else 4) if not 1 else 5
    x = (t if (t := 3) else 4) if 1 or (t := 7) else 5
    return v + u + x + p


print(never(1))
print([c for c in [1, 2] if not (1 or (v := c))], any(c for c in [1, 2] if not (1 or (v := c))))
if 0 and (z := 3):
    print(z)
if 1 and (z := 3):
    print(z)
while 1 or (z := 4):
    break
if (n and 2.5) and (z := 6) == 6:
    print(z)

# In what is set.
xs = [1, 2, 3]
xs[(j := 1)] = 5
xs[(j := 0)] += j + 1
print(xs, j)
xs[(j := 1) : (e := 3)] = [j, j]
xs[(lambda: 0)()] = (lambda: 7)()
print(xs, j, e)
del xs[(j := 2)]
print(xs, j)

# The items of `any` and `all` only have to be true or not.
print(any(x and x > 4 for x in xs), any(x > 2 and "a" * x for x in xs), all(x or "" for x in xs))
print(any(x and x > y for x in xs for y in xs if y))

# Loops of its own in the `else` can be left.
for k in [1, 2]:
    n = 0
    while (n := n + 1) < 3:
        print(n)
    else:
        for i in [1, 2]:
            if i > 1:
                break
        m = 0
        while (m := m + 1) < 3:
            if m == 2:
                break
        else:
            print("no break")
        print("else", n, m)


def few(n: int) -> Iterator[int]:
    for x in range(n):
        if (y := x * x) > 5:
            return None
        yield y
    return


print(list(few(2)), list(few(9)))

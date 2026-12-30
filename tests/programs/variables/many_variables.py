# More variables than a processor has registers.


def mixed(n: int) -> int:
    return (n * 7919 + 104729) & 0xFFFF


def digits(n: int) -> int:
    return 0 if n == 0 else 1 + digits(n // 10)


# All of them wait for the end of two loops, and some only have their value after a choice.
def wait(a: int, b: int, c: int, d: int, e: int) -> int:
    f = a - b
    g = abs(f)
    h = mixed(a)
    i = b if h > 30000 else c
    j = mixed(i)
    k = d if (i if j > 30000 else e) > a else f
    l = mixed(k) << 7
    m = (l if g > d else k) & 0xFFFFFF
    n = h * 3 & 0xFFFF
    o = n if m != k else j
    p = mixed(o)
    q = (a if p < g else m) if e != p else c
    if h < 0:
        print("never")
    r = 0
    s = 0
    for t in range(5):
        r = q * 3 % 1000003
        s = min(q // 47 + (l << 3), ~(c if o == n else b)) % 1000003
        for u in range(5):
            r = mixed(r + u) + digits(r)
            s = p * -1 % 1000003
            if r > s and g <= m:
                r += t
    return a ^ b ^ c ^ d ^ e ^ f ^ g ^ h ^ i ^ j ^ k ^ l ^ m ^ n ^ o ^ p ^ q ^ r ^ s


def many_arguments(
    a: int, b: float, c: int, d: float, e: int, f: float, g: int, h: float, i: int, j: float, k: int, l: float,
    m: int, n: float, o: int, p: float, q: int, r: float, s: int, t: float, left: int,
) -> float:
    if left == 0:
        return a - b + c - d + e - f + g - h + i - j + k - l + m - n + o - p + q - r + s - t
    return many_arguments(c, d, e, f, g, h, i, j, k, l, m, n, o, p, q, r, s, t, a, b, left - 1) * 1.5 + t - a


# Each round gives the values to each other in a circle.
def circle(rounds: int) -> str:
    a, b, c, d, e, f, g, h = 1, 2, 3, 4, 5, 6, 7, 8
    i, j, k, l, m, n, o, p = 9, 10, 11, 12, 13, 14, 15, 16
    q, r, s, t, u, v, w, x = 17, 18, 19, 20, 21, 22, 23, 24
    y, z = 0.5, 1.5
    for _ in range(rounds):
        a, b, c, d, e, f, g, h, i, j, k, l = b, c, d, e, f, g, h, i, j, k, l, a
        m, n, o, p, q, r, s, t, u, v, w, x = x, m, n, o, p, q, r, s, t, u, v, w
        y, z = z, y + 0.25
    return f"{a} {b} {c} {d} {e} {f} {g} {h} {i} {j} {k} {l} {m} {n} {o} {p} {q} {r} {s} {t} {u} {v} {w} {x} {y} {z}"


def floats(x: float, rounds: int) -> float:
    a, b, c, d, e, f, g, h = x, x + 1, x + 2, x + 3, x + 4, x + 5, x + 6, x + 7
    i, j, k, l, m, n, o, p = x / 2, x / 3, x / 4, x / 5, x / 6, x / 7, x / 8, x / 9
    q, r, s, t, u, v, w, y = -x, 1 - x, 2 - x, 3 - x, 4 - x, 5 - x, 6 - x, 7 - x
    z = float("nan")
    for round_ in range(rounds):
        a, b, c, d = a + b * 0.5, b - c * 0.25, c + d * 0.125, d - a * 0.0625
        e, f, g, h = max(e, f), min(f, g), abs(g - h), -h if h > 0 else h + round_
        i, j, k, l = i + mixed(round_), j - i, k + j, l if l < k else k
        if z == z or z < a:
            m = z
    return a + b + c + d + e + f + g + h + i + j + k + l + m + n + o + p + q + r + s + t + u + v + w + y


for start in range(6):
    print(wait(start, 1 << 60, -5 * start, start << 40, 77), wait(start * 9999, 3, 1000003, -1, start))
    print(many_arguments(1, 2.5, 3, 4.5, 5, 6.5, 7, 8.5, 9, 10.5, 11, 12.5, 13, 14.5, 15, 16.5, 17, 18.5, 19, 20.5, start))
    print(circle(start * 5))
    print(floats(start - 2.5, start * 3))

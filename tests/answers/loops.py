"""What the parts of a loop with texts, sets and dictionaries cost."""


def f(words: list[str], d: dict[str, int]) -> str:
    out = ""
    for w in words:
        out += w
        out += ", "
        both = out + w
        n = d[w]
        d[w] = n + 1
        print(both, w in words, w + "!", str(n))
        s = set(words)
        t = {n: w}
        u = s | {w}
        k = [n] * 3
        k.insert(0, 1)
        k.pop(0)
    return out


print(f(["a", "b"], {"a": 1, "b": 2}))

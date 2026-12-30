"""Numbers beyond 64 bits as places in a text, and in every format."""


def f(b: int, s: str) -> None:
    print(
        s[-b:b],
        s.find("a", -b, b),
        s.count("b", -b),
        s.startswith("a", b),
        [1, 2, 3][-b:b],
        [1, 2, 3][::b],
        s[::-b],
        s[b:-b:-1],
    )
    print(f"{b:,} {b:x} {b:>40} {b:+} {b!r} {str(b)[:5]} {hex(b)} {b:e} {b:.3f}")
    print(int(str(b)) == b, int("9" * 30) + 1, -int("9" * 19))


f(10**30, "abab")
f(5, "abab")
f(2**63 - 1, "abab")
print("a" * -10)

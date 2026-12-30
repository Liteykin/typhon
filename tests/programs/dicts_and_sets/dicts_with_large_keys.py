"""Keys at the ends of 64 bits, and numbers beyond them that aren't there."""


def number(x: int | float | str) -> int | float | str:
    return x


low, high = -(2**63), 2**63 - 1
d = {low: "low", high: "high", 0: "zero", 2**62: "some"}
for n in [low, high, 0, 2**62, -(2**62)]:
    print(n in d, d.get(n, "nothing"), n in {low, high}, n in [low, high])
for n in range(3):
    more = high * n - n + 1
    print(more in d, d.get(more, "nothing"), -more - 2 in d)
d[low] += "est"
print(d[low], len(d), d.pop(low), low in d, d)
print(number(low) in d, number(-(2.0**63)) in {low: 1}, number(2.0**62) in d, number(2.0**63) in d)

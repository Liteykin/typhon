"""Names that are set in the middle of a test, inside of `and`, `or`, `not` and other tests."""


def find(texts: list[str], wanted: str) -> int:
    for number, text in enumerate(texts):
        if text == wanted:
            return number
    return -1


def words(line: str) -> str:
    if (size := len(line)) > 3 and (half := size // 2) > 1 or (half := 0) == size:
        return f"{size} {half}"
    if not ((first := line[:1]) == "a" and (last := line[-1:]) == "b"):
        return first
    return first + last


texts = ["a", "bb", "ccc"]
print([words(line) for line in ["abcdef", "", "ab", "xyz", "axb"]])
if ((at := find(texts, "bb")) > 0 or (at := find(texts, "a")) == 0) == True:
    print("found", at)
if not ((at := find(texts, "zz")) > 0 or (at := find(texts, "a")) == 0) is False:
    print("not found", at)
is_there = (at := find(texts, "ccc")) > 0 and (size := len(texts[at])) > 2
print(is_there, at)
both = ((one := find(texts, "a")) == 0 and (two := find(texts, "bb")) == 1) != False
print(both, one)
print("yes" if (n := len(texts)) > 2 and (m := n * 2) > 5 else "no", n)
while (n := n - 1) > 0 and (rest := texts[n:]):
    print(n, rest)
print([(n, half) for n in range(6) if n % 2 == 0 and (half := n // 2) > 0])

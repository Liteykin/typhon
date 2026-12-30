"""A single word stays whole. Empty pieces and separators at block boundaries survive joining."""

words = [str(n) * 2000 for n in range(10, 15)]
pieces = [word.split() for word in words for _ in range(4)]
print(sum(len(piece[0]) for piece in pieces), all(len(piece) == 1 for piece in pieces))
for size in [0, 1, 2, 31, 62, 63, 64, 65, 127, 128, 129]:
    for sep in ["|", "\0", "é"]:
        for end in ["", "a", "地"]:
            text = sep + "x" * size + sep + end + sep
            parts = text.split(sep)
            print(len(parts), sep.join(parts) == text, len("".join(parts)), "".join(parts)[-2:])
print("".join([]), "a".join([""]), "".join(["", "a", "", "é", ""]), "abc".split("x"))

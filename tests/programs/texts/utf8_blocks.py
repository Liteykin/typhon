"""A multibyte character can cross either end of a block during forward and backward indexing."""

for n in [0, 1, 7, 8, 15, 16, 17, 30, 31, 32, 33, 63, 64, 65]:
    for c in ["a", "é", "日", "🐍"]:
        text = ("a" * n + c + "β" * 7 + "𐀀" + "z") * 4
        print(len(text), text[n], text[-n - 1], text[1::7], text[::-13])
        print(sum(ord(text[i]) for i in range(len(text) - 1, -1, -1)))

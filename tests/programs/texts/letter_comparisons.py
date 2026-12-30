"""One non-ASCII letter at different offsets, and literal comparisons through the first eight bytes."""


def compare(word: str) -> None:
    print(word == "abcdefgh", "a\0" == word, word < "abcdefgh", "a\0" >= word, word > "é", "" < word)


def codes(text: str) -> int:
    total = 0
    for letter in text:
        total += ord(letter)
    return total


for word in ["", "a", "a\0", "a\0\0", "abcdefg", "abcdefgh", "abcdefgh\0", "abcdefghi", "é", "日"]:
    compare(word)
for special in ["a", "é", "日", "🦊"]:
    for at in [0, 1, 7, 8, 15, 16, 63, 64]:
        text = "a" * at + special + "b" * (64 - at)
        print(codes(text), text[at], text[-1], text[0])
print([ord(chr(i)) for i in range(129)])

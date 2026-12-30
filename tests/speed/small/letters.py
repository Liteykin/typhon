"""Texts letter by letter: turned around, compared, replaced and searched."""


def is_same_backwards(text: str) -> bool:
    start, stop = 0, len(text) - 1
    while start < stop:
        if text[start] != text[stop]:
            return False
        start += 1
        stop -= 1
    return True


def main() -> None:
    words = [str(i * 7919 % 100_003) for i in range(50_000)]
    count = 0
    for _ in range(10):
        for word in words:
            both = word + word[::-1]
            if is_same_backwards(both):
                count += 1
            if word == word[::-1]:
                count += 1
            if word.startswith("12") or word.endswith("34") or "99" in word:
                count += len(word.replace("9", "nine"))
    print(count)


main()
